//! Shared types for TeamSpeak 3 client

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// Unique identifier for a TeamSpeak identity (P-256 keypair)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IdentityId(pub Uuid);

impl IdentityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for IdentityId {
    fn default() -> Self {
        Self::new()
    }
}

/// TeamSpeak server connection info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub id: Uuid,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub password: Option<String>,
    pub nickname: String,
    pub identity_id: IdentityId,
    pub created_at: DateTime<Utc>,
    pub last_connected: Option<DateTime<Utc>>,
}

/// Channel in a TeamSpeak server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub topic: Option<String>,
    pub description: Option<String>,
    pub password: Option<String>,
    pub max_clients: u32,
    pub current_clients: u32,
    pub is_default: bool,
    pub is_permanent: bool,
    pub is_semi_permanent: bool,
    pub codec: Codec,
    pub codec_quality: u8,
    pub talk_power: i32,
    pub needed_talk_power: i32,
    pub order: i32,
}

/// Supported audio codecs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Codec {
    SpeexNarrowband = 0,
    SpeexWideband = 1,
    SpeexUltrawideband = 2,
    CeltMono = 3,
    OpusVoice = 4,
    OpusMusic = 5,
}

impl Default for Codec {
    fn default() -> Self {
        Codec::OpusVoice
    }
}

/// User/client in a channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u64,           // Client ID (server-assigned)
    pub database_id: u64,  // Database ID (persistent)
    pub nickname: String,
    pub unique_id: String, // Identity unique ID
    pub server_groups: Vec<u64>,
    pub channel_group: u64,
    pub is_muted: bool,
    pub is_deafened: bool,
    pub is_self_muted: bool,
    pub is_self_deafened: bool,
    pub is_recording: bool,
    pub is_talking: bool,
    pub is_priority_speaker: bool,
    pub idle_time: u32,
    pub connection_time: DateTime<Utc>,
    pub platform: Platform,
    pub away_message: Option<String>,
    pub country: Option<String>,
}

/// Client platform
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    Windows,
    Linux,
    MacOS,
    Android,
    IOs,
    Web,
    Unknown,
}

impl Default for Platform {
    fn default() -> Self {
        Platform::Unknown
    }
}

/// Server group/role
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerGroup {
    pub id: u64,
    pub name: String,
    pub icon_id: Option<u64>,
    pub is_default: bool,
}

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: Uuid,
    pub sender_id: u64,
    pub sender_name: String,
    pub target_mode: MessageTarget,
    pub target_id: u64, // channel ID or client ID
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

/// Message target type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageTarget {
    Server = 1,
    Channel = 2,
    Private = 3,
}

/// Connection state
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Authenticating,
    Authenticated,
    Reconnecting,
    Failed(String),
}


impl Default for ConnectionState {
    fn default() -> Self {
        ConnectionState::Disconnected
    }
}

/// Voice transmission mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceMode {
    VoiceActivation,
    PushToTalk,
    Continuous,
}

impl Default for VoiceMode {
    fn default() -> Self {
        VoiceMode::VoiceActivation
    }
}

/// Voice settings (mirrors TS3 client settings)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceSettings {
    pub mode: VoiceMode,
    pub ptt_key: Option<String>,           // Key binding for PTT
    pub vad_level: i32,                    // Voice activation detection level (0-100)
    pub noise_suppression: bool,
    pub noise_suppression_level: u8,       // 0-100
    pub automatic_gain_control: bool,
    pub echo_cancellation: bool,
    pub opus_bitrate: u32,                 // bits per second
    pub opus_complexity: u8,               // 0-10
    pub opus_fec: bool,                    // Forward error correction
    pub opus_dtx: bool,                    // Discontinuous transmission
    pub opus_packet_loss: u8,              // Expected packet loss %
    pub volume_in: f32,                    // Microphone volume 0.0-2.0
    pub volume_out: f32,                   // Speaker volume 0.0-2.0
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            mode: VoiceMode::VoiceActivation,
            ptt_key: None,
            vad_level: 30,
            noise_suppression: true,
            noise_suppression_level: 50,
            automatic_gain_control: true,
            echo_cancellation: true,
            opus_bitrate: 32000,
            opus_complexity: 5,
            opus_fec: true,
            opus_dtx: true,
            opus_packet_loss: 10,
            volume_in: 1.0,
            volume_out: 1.0,
        }
    }
}

/// Notification settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub sound_enabled: bool,
    pub sound_pack: String,
    pub keywords: Vec<String>,
    pub notify_on_join: bool,
    pub notify_on_leave: bool,
    pub notify_on_message: bool,
    pub notify_on_poke: bool,
    pub suppress_while_focused: bool,
    pub priority_contacts: Vec<u64>, // database IDs
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            sound_enabled: true,
            sound_pack: "TS3 Classic".to_string(),
            keywords: vec![],
            notify_on_join: true,
            notify_on_leave: true,
            notify_on_message: true,
            notify_on_poke: true,
            suppress_while_focused: false,
            priority_contacts: vec![],
        }
    }
}

/// Theme configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    pub colors: ThemeColors,
    pub density: Density,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub bg_primary: String,
    pub bg_secondary: String,
    pub bg_tertiary: String,
    pub fg_primary: String,
    pub fg_secondary: String,
    pub fg_muted: String,
    pub accent: String,
    pub accent_hover: String,
    pub border: String,
    pub speaking: String,
    pub muted: String,
    pub deafened: String,
    pub priority_speaker: String,
    pub online: String,
    pub away: String,
    pub busy: String,
    pub offline: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Density {
    Compact,
    Comfortable,
    Spacious,
}

impl Default for Density {
    fn default() -> Self {
        Density::Comfortable
    }
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemeConfig,
    pub voice: VoiceSettings,
    pub notifications: NotificationSettings,
    pub language: String,
    pub auto_connect: Vec<Uuid>, // Server IDs to auto-connect
    pub minimize_to_tray: bool,
    pub start_minimized: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeConfig {
                name: "Tokyo Night".to_string(),
                colors: ThemeColors {
                    bg_primary: "#1a1b26".to_string(),
                    bg_secondary: "#24283b".to_string(),
                    bg_tertiary: "#414868".to_string(),
                    fg_primary: "#c0caf5".to_string(),
                    fg_secondary: "#a9b1d6".to_string(),
                    fg_muted: "#565f89".to_string(),
                    accent: "#7aa2f7".to_string(),
                    accent_hover: "#89b4fa".to_string(),
                    border: "#292e42".to_string(),
                    speaking: "#9ece6a".to_string(),
                    muted: "#f7768e".to_string(),
                    deafened: "#ff9e64".to_string(),
                    priority_speaker: "#e0af68".to_string(),
                    online: "#9ece6a".to_string(),
                    away: "#e0af68".to_string(),
                    busy: "#f7768e".to_string(),
                    offline: "#565f89".to_string(),
                },
                density: Density::Comfortable,
            },
            voice: VoiceSettings::default(),
            notifications: NotificationSettings::default(),
            language: "en".to_string(),
            auto_connect: vec![],
            minimize_to_tray: true,
            start_minimized: false,
        }
    }
}