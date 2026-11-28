//! TeamSpeak 3 soundpack system
//! Replicates the 5 classic soundpacks: TS3 Classic, Tactical Radio, Studio Chime, Esports Beep, Silent

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use ts3_core::types::VoiceSettings;

/// Sound event types that can be triggered
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoundEvent {
    // Connection events
    Connected,
    Disconnected,
    ConnectionFailed,

    // Channel events
    ChannelJoined,
    ChannelLeft,
    ChannelCreated,
    ChannelDeleted,

    // User events
    UserJoined,
    UserLeft,
    UserKicked,
    UserBanned,

    // Chat events
    MessageReceived,
    PrivateMessageReceived,
    ChannelMessageReceived,
    ServerMessageReceived,
    PokeReceived,

    // Voice events
    VoiceActivation,
    VoiceDeactivation,
    PushToTalkPress,
    PushToTalkRelease,
    MuteToggled,
    DeafenToggled,

    // System events
    Error,
    Warning,
    Info,

    // File transfer
    FileTransferStarted,
    FileTransferCompleted,
    FileTransferFailed,
}

/// Sound pack definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundPack {
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub sounds: HashMap<SoundEvent, SoundAsset>,
}

/// Individual sound asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundAsset {
    pub filename: String,
    pub volume: f32,      // 0.0 - 1.0
    pub pitch: f32,       // 0.5 - 2.0
    pub loop_count: u32,  // 0 = once, >0 = repeat count
}

/// Built-in sound packs
pub fn builtin_soundpacks() -> Vec<SoundPack> {
    vec![
        ts3_classic(),
        tactical_radio(),
        studio_chime(),
        esports_beep(),
        silent(),
    ]
}

/// TS3 Classic - Original TeamSpeak 3 sounds
fn ts3_classic() -> SoundPack {
    let mut sounds = HashMap::new();

    // Classic TS3 sound events
    macro_rules! add_sound {
        ($event:expr, $file:expr) => {
            sounds.insert($event, SoundAsset {
                filename: $file.to_string(),
                volume: 0.8,
                pitch: 1.0,
                loop_count: 0,
            });
        };
    }

    add_sound!(SoundEvent::Connected, "connected.wav");
    add_sound!(SoundEvent::Disconnected, "disconnected.wav");
    add_sound!(SoundEvent::ConnectionFailed, "connection_failed.wav");

    add_sound!(SoundEvent::ChannelJoined, "channel_joined.wav");
    add_sound!(SoundEvent::ChannelLeft, "channel_left.wav");
    add_sound!(SoundEvent::ChannelCreated, "channel_created.wav");
    add_sound!(SoundEvent::ChannelDeleted, "channel_deleted.wav");

    add_sound!(SoundEvent::UserJoined, "user_joined.wav");
    add_sound!(SoundEvent::UserLeft, "user_left.wav");
    add_sound!(SoundEvent::UserKicked, "user_kicked.wav");
    add_sound!(SoundEvent::UserBanned, "user_banned.wav");

    add_sound!(SoundEvent::MessageReceived, "message_received.wav");
    add_sound!(SoundEvent::PrivateMessageReceived, "private_message.wav");
    add_sound!(SoundEvent::ChannelMessageReceived, "channel_message.wav");
    add_sound!(SoundEvent::ServerMessageReceived, "server_message.wav");
    add_sound!(SoundEvent::PokeReceived, "poke.wav");

    add_sound!(SoundEvent::VoiceActivation, "voice_activation.wav");
    add_sound!(SoundEvent::VoiceDeactivation, "voice_deactivation.wav");
    add_sound!(SoundEvent::PushToTalkPress, "ptt_press.wav");
    add_sound!(SoundEvent::PushToTalkRelease, "ptt_release.wav");
    add_sound!(SoundEvent::MuteToggled, "mute_toggled.wav");
    add_sound!(SoundEvent::DeafenToggled, "deafen_toggled.wav");

    add_sound!(SoundEvent::Error, "error.wav");
    add_sound!(SoundEvent::Warning, "warning.wav");
    add_sound!(SoundEvent::Info, "info.wav");

    add_sound!(SoundEvent::FileTransferStarted, "file_transfer_started.wav");
    add_sound!(SoundEvent::FileTransferCompleted, "file_transfer_completed.wav");
    add_sound!(SoundEvent::FileTransferFailed, "file_transfer_failed.wav");

    SoundPack {
        name: "TS3 Classic".to_string(),
        description: "Original TeamSpeak 3 sound pack".to_string(),
        author: "TeamSpeak Systems GmbH".to_string(),
        version: "3.6.2".to_string(),
        sounds,
    }
}

/// Tactical Radio - Military-style radio sounds
fn tactical_radio() -> SoundPack {
    let mut sounds = HashMap::new();

    macro_rules! add_sound {
        ($event:expr, $file:expr, $vol:expr) => {
            sounds.insert($event, SoundAsset {
                filename: $file.to_string(),
                volume: $vol,
                pitch: 1.0,
                loop_count: 0,
            });
        };
    }

    add_sound!(SoundEvent::Connected, "radio_connect.wav", 0.9);
    add_sound!(SoundEvent::Disconnected, "radio_disconnect.wav", 0.9);
    add_sound!(SoundEvent::ConnectionFailed, "radio_fail.wav", 0.8);

    add_sound!(SoundEvent::ChannelJoined, "radio_channel_enter.wav", 0.7);
    add_sound!(SoundEvent::ChannelLeft, "radio_channel_exit.wav", 0.7);
    add_sound!(SoundEvent::ChannelCreated, "radio_affirmative.wav", 0.6);
    add_sound!(SoundEvent::ChannelDeleted, "radio_negative.wav", 0.6);

    add_sound!(SoundEvent::UserJoined, "radio_contact.wav", 0.8);
    add_sound!(SoundEvent::UserLeft, "radio_lost_contact.wav", 0.8);
    add_sound!(SoundEvent::UserKicked, "radio_eject.wav", 0.9);
    add_sound!(SoundEvent::UserBanned, "radio_ban.wav", 0.9);

    add_sound!(SoundEvent::MessageReceived, "radio_message_in.wav", 0.7);
    add_sound!(SoundEvent::PrivateMessageReceived, "radio_private_in.wav", 0.8);
    add_sound!(SoundEvent::ChannelMessageReceived, "radio_channel_in.wav", 0.7);
    add_sound!(SoundEvent::ServerMessageReceived, "radio_broadcast_in.wav", 0.7);
    add_sound!(SoundEvent::PokeReceived, "radio_poke.wav", 0.9);

    add_sound!(SoundEvent::VoiceActivation, "radio_tx_on.wav", 1.0);
    add_sound!(SoundEvent::VoiceDeactivation, "radio_tx_off.wav", 1.0);
    add_sound!(SoundEvent::PushToTalkPress, "radio_ptt_press.wav", 1.0);
    add_sound!(SoundEvent::PushToTalkRelease, "radio_ptt_release.wav", 1.0);
    add_sound!(SoundEvent::MuteToggled, "radio_mute.wav", 0.8);
    add_sound!(SoundEvent::DeafenToggled, "radio_deafen.wav", 0.8);

    add_sound!(SoundEvent::Error, "radio_error.wav", 1.0);
    add_sound!(SoundEvent::Warning, "radio_warning.wav", 0.9);
    add_sound!(SoundEvent::Info, "radio_info.wav", 0.7);

    add_sound!(SoundEvent::FileTransferStarted, "radio_transfer_start.wav", 0.7);
    add_sound!(SoundEvent::FileTransferCompleted, "radio_transfer_done.wav", 0.8);
    add_sound!(SoundEvent::FileTransferFailed, "radio_transfer_fail.wav", 0.9);

    SoundPack {
        name: "Tactical Radio".to_string(),
        description: "Military tactical radio style sounds".to_string(),
        author: "Community".to_string(),
        version: "1.0".to_string(),
        sounds,
    }
}

/// Studio Chime - Clean, modern chime sounds
fn studio_chime() -> SoundPack {
    let mut sounds = HashMap::new();

    macro_rules! add_sound {
        ($event:expr, $file:expr, $vol:expr) => {
            sounds.insert($event, SoundAsset {
                filename: $file.to_string(),
                volume: $vol,
                pitch: 1.0,
                loop_count: 0,
            });
        };
    }

    add_sound!(SoundEvent::Connected, "chime_connect.wav", 0.6);
    add_sound!(SoundEvent::Disconnected, "chime_disconnect.wav", 0.6);
    add_sound!(SoundEvent::ConnectionFailed, "chime_error.wav", 0.7);

    add_sound!(SoundEvent::ChannelJoined, "chime_up.wav", 0.5);
    add_sound!(SoundEvent::ChannelLeft, "chime_down.wav", 0.5);
    add_sound!(SoundEvent::ChannelCreated, "chime_create.wav", 0.5);
    add_sound!(SoundEvent::ChannelDeleted, "chime_delete.wav", 0.5);

    add_sound!(SoundEvent::UserJoined, "chime_join.wav", 0.6);
    add_sound!(SoundEvent::UserLeft, "chime_leave.wav", 0.6);
    add_sound!(SoundEvent::UserKicked, "chime_kick.wav", 0.7);
    add_sound!(SoundEvent::UserBanned, "chime_ban.wav", 0.7);

    add_sound!(SoundEvent::MessageReceived, "chime_message.wav", 0.5);
    add_sound!(SoundEvent::PrivateMessageReceived, "chime_pm.wav", 0.6);
    add_sound!(SoundEvent::ChannelMessageReceived, "chime_channel.wav", 0.5);
    add_sound!(SoundEvent::ServerMessageReceived, "chime_broadcast.wav", 0.5);
    add_sound!(SoundEvent::PokeReceived, "chime_poke.wav", 0.7);

    add_sound!(SoundEvent::VoiceActivation, "chime_mic_on.wav", 0.6);
    add_sound!(SoundEvent::VoiceDeactivation, "chime_mic_off.wav", 0.6);
    add_sound!(SoundEvent::PushToTalkPress, "chime_ptt_on.wav", 0.6);
    add_sound!(SoundEvent::PushToTalkRelease, "chime_ptt_off.wav", 0.6);
    add_sound!(SoundEvent::MuteToggled, "chime_mute.wav", 0.5);
    add_sound!(SoundEvent::DeafenToggled, "chime_deafen.wav", 0.5);

    add_sound!(SoundEvent::Error, "chime_error.wav", 0.7);
    add_sound!(SoundEvent::Warning, "chime_warning.wav", 0.6);
    add_sound!(SoundEvent::Info, "chime_info.wav", 0.5);

    add_sound!(SoundEvent::FileTransferStarted, "chime_transfer_start.wav", 0.5);
    add_sound!(SoundEvent::FileTransferCompleted, "chime_transfer_done.wav", 0.6);
    add_sound!(SoundEvent::FileTransferFailed, "chime_transfer_fail.wav", 0.7);

    SoundPack {
        name: "Studio Chime".to_string(),
        description: "Clean, modern studio chime sounds".to_string(),
        author: "Community".to_string(),
        version: "1.0".to_string(),
        sounds,
    }
}

/// Esports Beep - Minimal beep sounds for competitive gaming
fn esports_beep() -> SoundPack {
    let mut sounds = HashMap::new();

    macro_rules! add_sound {
        ($event:expr, $file:expr, $vol:expr) => {
            sounds.insert($event, SoundAsset {
                filename: $file.to_string(),
                volume: $vol,
                pitch: 1.0,
                loop_count: 0,
            });
        };
    }

    // Only essential sounds for competitive play
    add_sound!(SoundEvent::Connected, "beep_connect.wav", 0.5);
    add_sound!(SoundEvent::Disconnected, "beep_disconnect.wav", 0.5);
    add_sound!(SoundEvent::ConnectionFailed, "beep_fail.wav", 0.7);

    add_sound!(SoundEvent::UserJoined, "beep_join.wav", 0.4);
    add_sound!(SoundEvent::UserLeft, "beep_leave.wav", 0.4);
    add_sound!(SoundEvent::UserKicked, "beep_kick.wav", 0.6);
    add_sound!(SoundEvent::UserBanned, "beep_ban.wav", 0.6);

    add_sound!(SoundEvent::PrivateMessageReceived, "beep_pm.wav", 0.5);
    add_sound!(SoundEvent::PokeReceived, "beep_poke.wav", 0.6);

    add_sound!(SoundEvent::VoiceActivation, "beep_mic_on.wav", 0.4);
    add_sound!(SoundEvent::VoiceDeactivation, "beep_mic_off.wav", 0.4);
    add_sound!(SoundEvent::PushToTalkPress, "beep_ptt_on.wav", 0.4);
    add_sound!(SoundEvent::PushToTalkRelease, "beep_ptt_off.wav", 0.4);

    add_sound!(SoundEvent::Error, "beep_error.wav", 0.7);
    add_sound!(SoundEvent::Warning, "beep_warning.wav", 0.5);

    SoundPack {
        name: "Esports Beep".to_string(),
        description: "Minimal beeps for competitive gaming".to_string(),
        author: "Community".to_string(),
        version: "1.0".to_string(),
        sounds,
    }
}

/// Silent - No sounds at all
fn silent() -> SoundPack {
    SoundPack {
        name: "Silent".to_string(),
        description: "No sound notifications".to_string(),
        author: "TeamSpeak Systems GmbH".to_string(),
        version: "3.6.2".to_string(),
        sounds: HashMap::new(),
    }
}

/// Sound pack manager
pub struct SoundPackManager {
    packs: HashMap<String, SoundPack>,
    current_pack: String,
    enabled: bool,
    master_volume: f32,
}

impl SoundPackManager {
    pub fn new() -> Self {
        let mut packs = HashMap::new();
        for pack in builtin_soundpacks() {
            packs.insert(pack.name.clone(), pack);
        }

        Self {
            packs,
            current_pack: "TS3 Classic".to_string(),
            enabled: true,
            master_volume: 1.0,
        }
    }

    pub fn play(&self, event: SoundEvent) -> Option<SoundAsset> {
        if !self.enabled {
            return None;
        }

        let pack = self.packs.get(&self.current_pack)?;
        pack.sounds.get(&event).cloned()
    }

    pub fn set_pack(&mut self, name: &str) -> bool {
        if self.packs.contains_key(name) {
            self.current_pack = name.to_string();
            true
        } else {
            false
        }
    }

    pub fn current_pack(&self) -> &str {
        &self.current_pack
    }

    pub fn available_packs(&self) -> Vec<&str> {
        self.packs.keys().map(|s| s.as_str()).collect()
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
    }

    pub fn get_pack(&self, name: &str) -> Option<&SoundPack> {
        self.packs.get(name)
    }

    pub fn add_custom_pack(&mut self, pack: SoundPack) {
        self.packs.insert(pack.name.clone(), pack);
    }
}

impl Default for SoundPackManager {
    fn default() -> Self {
        Self::new()
    }
}