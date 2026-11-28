#[cfg(feature = "audio")]
mod audio_impl {
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::{mpsc, Mutex};
    use tracing::{debug, info, warn, error};
    use anyhow::Result;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{SampleFormat, SampleRate, StreamConfig, Device};
    use opus::{Encoder, Decoder, Channels, Application, Bitrate};
    use rubato::{Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction};
    use parking_lot::Mutex as ParkingMutex;

    use ts3_core::types::{VoiceSettings, VoiceMode};

    /// Audio sample format (f32, normalized -1.0 to 1.0)
    type Sample = f32;

    /// Audio frame (mono, 48kHz for Opus)
    const FRAME_SIZE: usize = 960; // 20ms at 48kHz
    const SAMPLE_RATE: u32 = 48000;
    const CHANNELS: Channels = Channels::Mono;

    /// Audio engine events
    #[derive(Debug, Clone)]
    pub enum AudioEvent {
        /// Captured audio data ready for encoding (PCM f32, mono, 48kHz)
        Captured(Vec<Sample>),
        /// Decoded audio data ready for playback (PCM f32, mono, 48kHz)
        Decoded(Vec<Sample>),
        /// Encoded Opus packet ready for network
        Encoded(Vec<u8>),
        /// Error occurred
        Error(String),
        /// Input/output device changed
        DeviceChanged,
    }

    /// Audio engine configuration
    #[derive(Debug, Clone)]
    pub struct AudioConfig {
        pub input_device: Option<String>,  // Device name, None = default
        pub output_device: Option<String>,
        pub voice_settings: VoiceSettings,
    }

    impl Default for AudioConfig {
        fn default() -> Self {
            Self {
                input_device: None,
                output_device: None,
                voice_settings: VoiceSettings::default(),
            }
        }
    }

    /// Audio capture state
    struct CaptureState {
        stream: Option<cpal::Stream>,
        encoder: Option<Encoder>,
        resampler: Option<SincFixedIn<Sample>>,
        input_sample_rate: u32,
        input_channels: u16,
        vad_buffer: Vec<Sample>,
        vad_energy: f32,
        is_transmitting: bool,
        ptt_pressed: bool,
    }

    /// Audio playback state
    struct PlaybackState {
        stream: Option<cpal::Stream>,
        decoder: Option<Decoder>,
        resampler: Option<SincFixedIn<Sample>>,
        output_sample_rate: u32,
        output_channels: u16,
        playback_buffer: Vec<Sample>,
        volume: f32,
    }

    /// Main audio engine
    pub struct AudioEngine {
        config: Arc<ParkingMutex<AudioConfig>>,
        capture: Arc<Mutex<CaptureState>>,
        playback: Arc<Mutex<PlaybackState>>,
        event_tx: mpsc::UnboundedSender<AudioEvent>,
        event_rx: Arc<Mutex<Option<mpsc::UnboundedReceiver<AudioEvent>>>>,
        host: cpal::Host,
    }

    impl AudioEngine {
        pub fn new(config: AudioConfig) -> Result<Self> {
            let host = cpal::default_host();
            let (tx, rx) = mpsc::unbounded_channel();

            Ok(Self {
                config: Arc::new(ParkingMutex::new(config)),
                capture: Arc::new(Mutex::new(CaptureState {
                    stream: None,
                    encoder: None,
                    resampler: None,
                    input_sample_rate: SAMPLE_RATE,
                    input_channels: 1,
                    vad_buffer: Vec::new(),
                    vad_energy: 0.0,
                    is_transmitting: false,
                    ptt_pressed: false,
                })),
                playback: Arc::new(Mutex::new(PlaybackState {
                    stream: None,
                    decoder: None,
                    resampler: None,
                    output_sample_rate: SAMPLE_RATE,
                    output_channels: 1,
                    playback_buffer: Vec::new(),
                    volume: 1.0,
                })),
                event_tx: tx,
                event_rx: Arc::new(Mutex::new(Some(rx))),
                host,
            })
        }

        /// Get event receiver
        pub async fn subscribe(&self) -> mpsc::UnboundedReceiver<AudioEvent> {
            self.event_rx.lock().await.take().unwrap()
        }

        /// Update voice settings
        pub fn set_voice_settings(&self, settings: VoiceSettings) {
            let mut config = self.config.lock();
            config.voice_settings = settings;
        }

        /// Set PTT key state
        pub async fn set_ptt(&self, pressed: bool) {
            let mut capture = self.capture.lock().await;
            capture.ptt_pressed = pressed;
            self.update_transmission_state(&mut capture).await;
        }

        /// Start audio capture
        pub async fn start_capture(&self) -> Result<()> {
            let mut capture = self.capture.lock().await;

            if capture.stream.is_some() {
                return Ok(());
            }

            // Initialize Opus encoder
            let encoder = Encoder::new(opus::SampleRate::Hz48000, Channels::Mono, opus::Application::Voip)?;
            encoder.set_bitrate(opus::Bitrate::BitsPerSecond(
                self.config.lock().voice_settings.opus_bitrate
            ))?;
            encoder.set_complexity(self.config.lock().voice_settings.opus_complexity)?;
            encoder.set_fec(self.config.lock().voice_settings.opus_fec)?;
            encoder.set_dtx(self.config.lock().voice_settings.opus_dtx)?;
            encoder.set_packet_loss_perc(self.config.lock().voice_settings.opus_packet_loss)?;

            // Get input device
            let device = self.get_input_device().await?;
            let config = device.default_input_config()?;
            let input_sample_rate = config.sample_rate().0;
            let input_channels = config.channels();

            info!("Starting capture: {}Hz, {}ch", input_sample_rate, input_channels);

            // Create resampler if needed
            let resampler = if input_sample_rate != SAMPLE_RATE || input_channels > 1 {
                let params = SincInterpolationParameters {
                    sinc_len: 256,
                    f_cutoff: 0.95,
                    interpolation: SincInterpolationType::Linear,
                    oversampling_factor: 128,
                    window: WindowFunction::BlackmanHarris2,
                };
                Some(SincFixedIn::new(
                    params,
                    (FRAME_SIZE * 2) as usize, // max input frames
                    1, // input channels (will handle multi-channel)
                    1, // output channels
                )?)
            } else {
                None
            };

            // Build input stream
            let event_tx = self.event_tx.clone();
            let capture_state = self.capture.clone();
            let config_arc = self.config.clone();

            let stream = device.build_input_stream(
                &config.into(),
                move |data: &[Sample], _: &cpal::InputCallbackInfo| {
                    // Handle capture callback
                    Self::handle_capture_callback(
                        data,
                        &capture_state,
                        &config_arc,
                        &event_tx,
                    );
                },
                |err| error!("Capture stream error: {}", err),
                None,
            )?;

            stream.play()?;

            capture.stream = Some(stream);
            capture.encoder = Some(encoder);
            capture.resampler = resampler;
            capture.input_sample_rate = input_sample_rate;
            capture.input_channels = input_channels;

            Ok(())
        }

        /// Stop audio capture
        pub async fn stop_capture(&self) -> Result<()> {
            let mut capture = self.capture.lock().await;
            if let Some(stream) = capture.stream.take() {
                drop(stream); // Stop the stream
            }
            capture.encoder = None;
            capture.resampler = None;
            Ok(())
        }

        /// Start audio playback
        pub async fn start_playback(&self) -> Result<()> {
            let mut playback = self.playback.lock().await;

            if playback.stream.is_some() {
                return Ok(());
            }

            // Initialize Opus decoder
            let decoder = Decoder::new(opus::SampleRate::Hz48000, Channels::Mono)?;

            // Get output device
            let device = self.get_output_device().await?;
            let config = device.default_output_config()?;
            let output_sample_rate = config.sample_rate().0;
            let output_channels = config.channels();

            info!("Starting playback: {}Hz, {}ch", output_sample_rate, output_channels);

            // Create resampler if needed
            let resampler = if output_sample_rate != SAMPLE_RATE || output_channels > 1 {
                let params = SincInterpolationParameters {
                    sinc_len: 256,
                    f_cutoff: 0.95,
                    interpolation: SincInterpolationType::Linear,
                    oversampling_factor: 128,
                    window: WindowFunction::BlackmanHarris2,
                };
                Some(SincFixedIn::new(
                    params,
                    FRAME_SIZE as usize,
                    1, // input channels (Opus is mono)
                    output_channels as usize,
                )?)
            } else {
                None
            };

            // Build output stream
            let playback_state = self.playback.clone();

            let stream = device.build_output_stream(
                &config.into(),
                move |data: &mut [Sample], _: &cpal::OutputCallbackInfo| {
                    Self::handle_playback_callback(data, &playback_state);
                },
                |err| error!("Playback stream error: {}", err),
                None,
            )?;

            stream.play()?;

            playback.stream = Some(stream);
            playback.decoder = Some(decoder);
            playback.resampler = resampler;
            playback.output_sample_rate = output_sample_rate;
            playback.output_channels = output_channels;
            playback.volume = self.config.lock().voice_settings.volume_out;

            Ok(())
        }

        /// Stop audio playback
        pub async fn stop_playback(&self) -> Result<()> {
            let mut playback = self.playback.lock().await;
            if let Some(stream) = playback.stream.take() {
                drop(stream);
            }
            playback.decoder = None;
            playback.resampler = None;
            Ok(())
        }

        /// Encode and send Opus packet (called from network layer)
        pub async fn encode_frame(&self, pcm: &[Sample]) -> Result<Vec<u8>> {
            let mut capture = self.capture.lock().await;
            if let Some(encoder) = &mut capture.encoder {
                let mut output = vec![0u8; 4000]; // Max Opus packet size
                let len = encoder.encode(pcm, &mut output)?;
                output.truncate(len);
                Ok(output)
            } else {
                Err(anyhow::anyhow!("Encoder not initialized"))
            }
        }

        /// Decode Opus packet and queue for playback
        pub async fn decode_packet(&self, opus_data: &[u8]) -> Result<()> {
            let mut playback = self.playback.lock().await;
            if let Some(decoder) = &mut playback.decoder {
                let mut pcm = vec![0.0; FRAME_SIZE];
                let frame_size = decoder.decode(Some(opus_data), &mut pcm, false)?;
                pcm.truncate(frame_size);

                // Apply volume
                let volume = playback.volume;
                for sample in &mut pcm {
                    *sample *= volume;
                }

                // Queue for playback
                playback.playback_buffer.extend(pcm);

                // Emit decoded event
                let _ = self.event_tx.send(AudioEvent::Decoded(pcm));
            }
            Ok(())
        }

        /// Get input device
        async fn get_input_device(&self) -> Result<Device> {
            let config = self.config.lock();
            if let Some(name) = &config.input_device {
                for device in self.host.input_devices()? {
                    if device.name()? == *name {
                        return Ok(device);
                    }
                }
            }
            Ok(self.host.default_input_device()
                .ok_or_else(|| anyhow::anyhow!("No default input device"))?)
        }

        /// Get output device
        async fn get_output_device(&self) -> Result<Device> {
            let config = self.config.lock();
            if let Some(name) = &config.output_device {
                for device in self.host.output_devices()? {
                    if device.name()? == *name {
                        return Ok(device);
                    }
                }
            }
            Ok(self.host.default_output_device()
                .ok_or_else(|| anyhow::anyhow!("No default output device"))?)
        }

        /// Capture callback - called from audio thread
        fn handle_capture_callback(
            data: &[Sample],
            capture_state: &Arc<Mutex<CaptureState>>,
            config: &Arc<ParkingMutex<AudioConfig>>,
            event_tx: &mpsc::UnboundedSender<AudioEvent>,
        ) {
            // Try to lock without blocking (audio thread)
            if let Some(mut capture) = capture_state.try_lock() {
                // Apply input volume
                let volume_in = config.lock().voice_settings.volume_in;
                let mut samples: Vec<Sample> = data.iter().map(|s| s * volume_in).collect();

                // Handle multi-channel input (convert to mono)
                if capture.input_channels > 1 {
                    let mut mono = Vec::with_capacity(samples.len() / capture.input_channels as usize);
                    for chunk in samples.chunks(capture.input_channels as usize) {
                        let sum: Sample = chunk.iter().sum();
                        mono.push(sum / chunk.len() as f32);
                    }
                    samples = mono;
                }

                // Resample if needed
                if let Some(resampler) = &mut capture.resampler {
                    let input_frames = samples.len();
                    let output_frames = (input_frames as f32 * SAMPLE_RATE as f32 / capture.input_sample_rate as f32) as usize;
                    let mut output = vec![0.0; output_frames];
                    let _ = resampler.process(&[samples], &mut [&mut output], None);
                    samples = output;
                }

                // Voice Activity Detection
                let settings = config.lock().voice_settings;
                capture.vad_buffer.extend(&samples);
                capture.vad_energy = Self::calculate_energy(&capture.vad_buffer);

                // Process in frames
                while capture.vad_buffer.len() >= FRAME_SIZE {
                    let frame: Vec<Sample> = capture.vad_buffer.drain(..FRAME_SIZE).collect();

                    // Check if we should transmit
                    let should_transmit = match settings.mode {
                        VoiceMode::Continuous => true,
                        VoiceMode::PushToTalk => capture.ptt_pressed,
                        VoiceMode::VoiceActivation => {
                            capture.vad_energy > (settings.vad_level as f32 / 100.0)
                        }
                    };

                    if should_transmit {
                        // Encode with Opus
                        if let Some(encoder) = &mut capture.encoder {
                            let mut opus_packet = vec![0u8; 4000];
                            if let Ok(len) = encoder.encode(&frame, &mut opus_packet) {
                                opus_packet.truncate(len);
                                let _ = event_tx.send(AudioEvent::Encoded(opus_packet));
                            }
                        }
                    }

                    // Always emit captured event for monitoring
                    let _ = event_tx.send(AudioEvent::Captured(frame));
                }
            }
        }

        /// Playback callback - called from audio thread
        fn handle_playback_callback(
            output: &mut [Sample],
            playback_state: &Arc<Mutex<PlaybackState>>,
        ) {
            if let Some(mut playback) = playback_state.try_lock() {
                let needed = output.len();
                let available = playback.playback_buffer.len();

                if available >= needed {
                    output.copy_from_slice(&playback.playback_buffer[..needed]);
                    playback.playback_buffer.drain(..needed);
                } else if available > 0 {
                    output[..available].copy_from_slice(&playback.playback_buffer);
                    output[available..].fill(0.0);
                    playback.playback_buffer.clear();
                } else {
                    output.fill(0.0);
                }
            } else {
                output.fill(0.0);
            }
        }

        /// Calculate RMS energy of audio buffer
        fn calculate_energy(buffer: &[Sample]) -> f32 {
            if buffer.is_empty() {
                return 0.0;
            }
            let sum_sq: f32 = buffer.iter().map(|s| s * s).sum();
            (sum_sq / buffer.len() as f32).sqrt()
        }

        /// Update transmission state based on voice mode
        async fn update_transmission_state(&self, capture: &mut CaptureState) {
            let config = self.config.lock();
            let should_transmit = match config.voice_settings.mode {
                VoiceMode::Continuous => true,
                VoiceMode::PushToTalk => capture.ptt_pressed,
                VoiceMode::VoiceActivation => {
                    capture.vad_energy > (config.voice_settings.vad_level as f32 / 100.0)
                }
            };

            if should_transmit != capture.is_transmitting {
                capture.is_transmitting = should_transmit;
                debug!("Transmission {}", if should_transmit { "started" } else { "stopped" });
            }
        }

        /// List available input devices
        pub fn list_input_devices(&self) -> Result<Vec<String>> {
            Ok(self.host.input_devices()?
                .filter_map(|d| d.name().ok())
                .collect())
        }

        /// List available output devices
        pub fn list_output_devices(&self) -> Result<Vec<String>> {
            Ok(self.host.output_devices()?
                .filter_map(|d| d.name().ok())
                .collect())
        }

        /// Set input device by name
        pub async fn set_input_device(&self, name: Option<String>) -> Result<()> {
            self.stop_capture().await?;
            self.config.lock().input_device = name;
            self.start_capture().await
        }

        /// Set output device by name
        pub async fn set_output_device(&self, name: Option<String>) -> Result<()> {
            self.stop_playback().await?;
            self.config.lock().output_device = name;
            self.start_playback().await
        }

        /// Set output volume
        pub fn set_output_volume(&self, volume: f32) {
            let mut config = self.config.lock();
            config.voice_settings.volume_out = volume.clamp(0.0, 2.0);
            if let Ok(mut playback) = self.playback.try_lock() {
                playback.volume = config.voice_settings.volume_out;
            }
        }

        /// Set input volume
        pub fn set_input_volume(&self, volume: f32) {
            let mut config = self.config.lock();
            config.voice_settings.volume_in = volume.clamp(0.0, 2.0);
        }
    }

    impl Drop for AudioEngine {
        fn drop(&mut self) {
            // Streams are dropped automatically when they go out of scope
        }
    }
}

// When audio feature is not enabled, provide a stub
#[cfg(not(feature = "audio"))]
pub struct AudioEngine;

#[cfg(not(feature = "audio"))]
impl AudioEngine {
    pub fn new(_config: AudioConfig) -> anyhow::Result<Self> {
        Err(anyhow::anyhow!("Audio feature not enabled"))
    }
}