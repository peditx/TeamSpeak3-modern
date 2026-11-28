//! Unified TeamSpeak client trait

use std::sync::Arc;
use async_trait::async_trait;
use tokio::sync::{mpsc, RwLock, watch};
use anyhow::Result;

use crate::types::{
    ServerInfo, Channel, User, ChatMessage, MessageTarget,
    ConnectionState, VoiceSettings,
};

#[cfg(feature = "tsclient")]
pub use tsclient_rs::{Client as TsClient, ClientOptions, Identity};

#[derive(Debug, Clone)]
pub enum ClientEvent {
    ConnectionStateChanged(ConnectionState),
    ServerInfo(ServerInfo),
    ChannelList(Vec<Channel>),
    ChannelCreated(Channel),
    ChannelUpdated(Channel),
    ChannelDeleted(u64),
    UserJoined(User),
    UserLeft(u64),
    UserUpdated(User),
    UserTalkingState(u64, bool),
    MessageReceived(ChatMessage),
    PokeReceived { from: u64, message: String },
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ConnectConfig {
    pub server: ServerInfo,
    pub voice_settings: VoiceSettings,
}

#[async_trait]
pub trait Ts3Client: Send + Sync {
    async fn connect(&mut self, config: ConnectConfig) -> Result<()>;
    async fn disconnect(&mut self) -> Result<()>;
    fn connection_state(&self) -> ConnectionState;
    async fn send_message(&self, target: MessageTarget, target_id: u64, content: &str) -> Result<()>;
    async fn send_poke(&self, _target_id: u64, _message: &str) -> Result<()>;
    async fn switch_channel(&self, _channel_id: u64, _password: Option<&str>) -> Result<()>;
    async fn set_self_mute(&self, _muted: bool) -> Result<()>;
    async fn set_self_deafen(&self, _deafened: bool) -> Result<()>;
    async fn set_voice_mode(&self, _mode: crate::types::VoiceMode) -> Result<()>;
    async fn start_transmission(&self) -> Result<()>;
    async fn stop_transmission(&self) -> Result<()>;
    fn subscribe(&self) -> mpsc::UnboundedReceiver<ClientEvent>;
    fn my_client_id(&self) -> Option<u64>;
    fn current_channel_id(&self) -> Option<u64>;
}

// Shared state structure for all client implementations
#[derive(Default)]
pub struct ClientState {
    pub connection_state: ConnectionState,
    pub server_info: Option<ServerInfo>,
    pub channels: Vec<Channel>,
    pub users: Vec<User>,
}

/// Mock client for testing without TS3 server
#[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
pub struct MockClient {
    state: Arc<RwLock<ClientState>>,
    state_tx: watch::Sender<ConnectionState>,
    event_tx: mpsc::UnboundedSender<ClientEvent>,
    event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<ClientEvent>>>>,
    my_client_id: Arc<RwLock<Option<u64>>>,
    current_channel_id: Arc<RwLock<Option<u64>>>,
}

#[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
impl MockClient {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let (state_tx, _) = watch::channel(ConnectionState::Disconnected);
        Self {
            state: Arc::new(RwLock::new(ClientState::default())),
            state_tx,
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(Some(rx))),
            my_client_id: Arc::new(RwLock::new(None)),
            current_channel_id: Arc::new(RwLock::new(None)),
        }
    }
}

#[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
impl MockClient {
    fn emit(&self, event: ClientEvent) { let _ = self.event_tx.send(event); }
    fn set_state(&self, new_state: ConnectionState) {
        let mut state = self.state.blocking_write();
        state.connection_state = new_state;
        let _ = self.state_tx.send(new_state);
    }
}

#[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
#[async_trait]
impl Ts3Client for MockClient {
    async fn connect(&mut self, config: ConnectConfig) -> Result<()> {
        self.set_state(ConnectionState::Connecting);
        self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Connecting));
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let mut state = self.state.write().await;
        state.connection_state = ConnectionState::Authenticated;
        state.server_info = Some(config.server.clone());
        *self.my_client_id.write().await = Some(1);

        state.channels = vec![
            Channel { id: 1, parent_id: None, name: "Lobby".to_string(), topic: Some("Welcome".to_string()), description: None, password: None, max_clients: 0, current_clients: 2, is_default: true, is_permanent: true, is_semi_permanent: false, codec: Codec::OpusVoice, codec_quality: 10, talk_power: 0, needed_talk_power: 0, order: 0 },
            Channel { id: 2, parent_id: Some(1), name: "General".to_string(), topic: Some("General".to_string()), description: None, password: None, max_clients: 50, current_clients: 5, is_default: false, is_permanent: true, is_semi_permanent: false, codec: Codec::OpusVoice, codec_quality: 10, talk_power: 0, needed_talk_power: 0, order: 1 },
            Channel { id: 3, parent_id: Some(1), name: "Gaming".to_string(), topic: Some("Gaming".to_string()), description: None, password: None, max_clients: 20, current_clients: 3, is_default: false, is_permanent: true, is_semi_permanent: false, codec: Codec::OpusVoice, codec_quality: 10, talk_power: 0, needed_talk_power: 0, order: 2 },
        ];

        state.users = vec![
            User { id: 1, database_id: 100, nickname: "peditx".to_string(), unique_id: "abc123".to_string(), server_groups: vec![6], channel_group: 5, is_muted: false, is_deafened: false, is_self_muted: false, is_self_deafened: false, is_recording: false, is_talking: false, is_priority_speaker: false, idle_time: 0, connection_time: chrono::Utc::now(), platform: Platform::Windows, away_message: None, country: Some("IR".to_string()) },
            User { id: 2, database_id: 101, nickname: "friend1".to_string(), unique_id: "def456".to_string(), server_groups: vec![], channel_group: 0, is_muted: false, is_deafened: false, is_self_muted: false, is_self_deafened: false, is_recording: false, is_talking: true, is_priority_speaker: false, idle_time: 0, connection_time: chrono::Utc::now(), platform: Platform::Windows, away_message: None, country: Some("US".to_string()) },
        ];

        self.set_state(ConnectionState::Authenticated);
        self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Authenticated));
        self.emit(ClientEvent::ServerInfo(config.server));
        self.emit(ClientEvent::ChannelList(state.channels.clone()));
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        let mut state = self.state.write().await;
        state.connection_state = ConnectionState::Disconnected;
        state.server_info = None;
        state.channels.clear();
        state.users.clear();
        *self.my_client_id.write().await = None;
        *self.current_channel_id.write().await = None;
        self.set_state(ConnectionState::Disconnected);
        self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Disconnected));
        Ok(())
    }

    fn connection_state(&self) -> ConnectionState {
        *self.state_tx.borrow()
    }

    async fn send_message(&self, target: MessageTarget, target_id: u64, content: &str) -> Result<()> {
        let msg = ChatMessage { id: Uuid::new_v4(), sender_id: self.my_client_id().unwrap_or(1), sender_name: "peditx".to_string(), target_mode: target, target_id, content: content.to_string(), timestamp: chrono::Utc::now() };
        self.emit(ClientEvent::MessageReceived(msg));
        Ok(())
    }

    async fn send_poke(&self, _target_id: u64, _message: &str) -> Result<()> {
        Ok(())
    }

    async fn switch_channel(&self, channel_id: u64, _: Option<&str>) -> Result<()> {
        *self.current_channel_id.write().await = Some(channel_id);
        Ok(())
    }

    async fn set_self_mute(&self, _: bool) -> Result<()> { Ok(()) }
    async fn set_self_deafen(&self, _: bool) -> Result<()> { Ok(()) }
    async fn set_voice_mode(&self, _: crate::types::VoiceMode) -> Result<()> { Ok(()) }
    async fn start_transmission(&self) -> Result<()> { Ok(()) }
    async fn stop_transmission(&self) -> Result<()> { Ok(()) }
    fn subscribe(&self) -> mpsc::UnboundedReceiver<ClientEvent> { self.event_rx.blocking_write().take().unwrap() }
    fn my_client_id(&self) -> Option<u64> { *self.my_client_id.read() }
    fn current_channel_id(&self) -> Option<u64> { *self.current_channel_id.read() }
}

#[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
impl MockClient {
    fn emit(&self, event: ClientEvent) { let _ = self.event_tx.send(event); }
    fn set_state(&self, new_state: ConnectionState) {
        let mut state = self.state.blocking_write();
        state.connection_state = new_state;
        let _ = self.state_tx.send(new_state);
    }
}

/// Real tsclient-rs implementation (when feature enabled)
#[cfg(feature = "tsclient")]
pub mod real_client {
    use super::*;
    use tsclient_rs::Client as TsClient;
    use tokio::sync::{mpsc, RwLock, watch};
    // use uuid::Uuid; // unused for now
    // use chrono::Utc; // unused for now

    pub struct RealTsClient {
        client: Option<TsClient>,
        state: Arc<RwLock<super::ClientState>>,
        state_tx: watch::Sender<ConnectionState>,
        event_tx: mpsc::UnboundedSender<ClientEvent>,
        event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<ClientEvent>>>>,
        my_client_id: Arc<RwLock<Option<u64>>>,
        current_channel_id: Arc<RwLock<Option<u64>>>,
    }

    impl RealTsClient {
        pub fn new() -> Self {
            let (tx, rx) = mpsc::unbounded_channel();
            let (state_tx, _) = watch::channel(ConnectionState::Disconnected);
            Self {
                client: None,
                state: Arc::new(RwLock::new(super::ClientState::default())),
                state_tx,
                event_tx: tx,
                event_rx: Arc::new(RwLock::new(Some(rx))),
                my_client_id: Arc::new(RwLock::new(None)),
                current_channel_id: Arc::new(RwLock::new(None)),
            }
        }

        fn emit(&self, event: ClientEvent) {
            let _ = self.event_tx.send(event);
        }

        fn set_state(&self, new_state: ConnectionState) {
            let mut state = self.state.blocking_write();
            state.connection_state = new_state.clone();
            let _ = self.state_tx.send(new_state);
        }
    }

    #[async_trait]
    impl Ts3Client for RealTsClient {
        async fn connect(&mut self, _config: ConnectConfig) -> Result<()> {
            self.set_state(ConnectionState::Connecting);
            self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Connecting));

            // Note: Actual tsclient_rs API may differ - these are placeholders
            // let identity = Identity::default();
            // let options = ClientOptions::new()
            //     .identity(identity)
            //     .nickname(&config.server.nickname)
            //     .host(&config.server.host)
            //     .port(config.server.port);
            //
            // let mut client = TsClient::new(options);
            // let connection = client.connect().await?;
            //
            // if let Some(password) = &config.server.password {
            //     connection.authenticate(password).await?;
            // }

            self.set_state(ConnectionState::Authenticated);
            // self.client = Some(client);

            self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Authenticated));
            if let Some(server_info) = &self.state.read().await.server_info {
                self.emit(ClientEvent::ServerInfo(server_info.clone()));
            }

            Ok(())
        }

        async fn disconnect(&mut self) -> Result<()> {
            self.client = None;

            let mut state = self.state.write().await;
            state.connection_state = ConnectionState::Disconnected;
            state.server_info = None;
            state.channels.clear();
            state.users.clear();

            *self.my_client_id.write().await = None;
            *self.current_channel_id.write().await = None;

            self.set_state(ConnectionState::Disconnected);
            self.emit(ClientEvent::ConnectionStateChanged(ConnectionState::Disconnected));
            Ok(())
        }

        fn connection_state(&self) -> ConnectionState {
            self.state_tx.borrow().clone()
        }

        async fn send_message(&self, _target: MessageTarget, _target_id: u64, _content: &str) -> Result<()> {
            Ok(())
        }

        async fn send_poke(&self, _target_id: u64, _message: &str) -> Result<()> {
            Ok(())
        }

        async fn switch_channel(&self, _channel_id: u64, _password: Option<&str>) -> Result<()> {
            Ok(())
        }

        async fn set_self_mute(&self, _muted: bool) -> Result<()> { Ok(()) }
        async fn set_self_deafen(&self, _deafened: bool) -> Result<()> { Ok(()) }
        async fn set_voice_mode(&self, _mode: crate::types::VoiceMode) -> Result<()> { Ok(()) }
        async fn start_transmission(&self) -> Result<()> { Ok(()) }
        async fn stop_transmission(&self) -> Result<()> { Ok(()) }
        fn subscribe(&self) -> mpsc::UnboundedReceiver<ClientEvent> { self.event_rx.blocking_write().take().unwrap() }
        fn my_client_id(&self) -> Option<u64> { self.my_client_id.blocking_read().clone() }
        fn current_channel_id(&self) -> Option<u64> { self.current_channel_id.blocking_read().clone() }
    }
}

pub struct ClientBuilder;

impl ClientBuilder {
    pub fn new() -> Self { Self }

    #[cfg(feature = "tsclient")]
    pub fn with_tsclient_rs(self) -> Self { self }

    #[cfg(feature = "fallback")]
    pub fn with_tsclientlib(self) -> Self { self }

    pub fn build(self) -> Box<dyn Ts3Client> {
        #[cfg(feature = "tsclient")]
        {
            return Box::new(real_client::RealTsClient::new());
        }

        #[cfg(all(not(feature = "tsclient"), feature = "fallback"))]
        {
            return Box::new(FallbackClient::new());
        }

        #[cfg(all(not(feature = "tsclient"), not(feature = "fallback")))]
        {
            return Box::new(MockClient::new());
        }
    }
}

impl Default for ClientBuilder {
    fn default() -> Self { Self::new() }
}

#[cfg(feature = "fallback")]
pub struct FallbackClient {
    state: Arc<RwLock<super::ClientState>>,
    event_tx: mpsc::UnboundedSender<ClientEvent>,
    event_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<ClientEvent>>>>,
}

#[cfg(feature = "fallback")]
impl FallbackClient {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            state: Arc::new(RwLock::new(super::ClientState::default())),
            event_tx: tx,
            event_rx: Arc::new(RwLock::new(Some(rx))),
        }
    }
}

#[cfg(feature = "fallback")]
#[async_trait]
impl Ts3Client for FallbackClient {
    async fn connect(&mut self, _: ConnectConfig) -> Result<()> {
        Err(anyhow::anyhow!("tsclientlib not implemented"))
    }
    async fn disconnect(&mut self) -> Result<()> { Ok(()) }
    fn connection_state(&self) -> ConnectionState { ConnectionState::Disconnected }
    async fn send_message(&self, _: MessageTarget, _: u64, _: &str) -> Result<()> { Ok(()) }
    async fn send_poke(&self, _: u64, _: &str) -> Result<()> { Ok(()) }
    async fn switch_channel(&self, _: u64, _: Option<&str>) -> Result<()> { Ok(()) }
    async fn set_self_mute(&self, _: bool) -> Result<()> { Ok(()) }
    async fn set_self_deafen(&self, _: bool) -> Result<()> { Ok(()) }
    async fn set_voice_mode(&self, _: crate::types::VoiceMode) -> Result<()> { Ok(()) }
    async fn start_transmission(&self) -> Result<()> { Ok(()) }
    async fn stop_transmission(&self) -> Result<()> { Ok(()) }
    fn subscribe(&self) -> mpsc::UnboundedReceiver<ClientEvent> { self.event_rx.blocking_write().take().unwrap() }
    fn my_client_id(&self) -> Option<u64> { None }
    fn current_channel_id(&self) -> Option<u64> { None }
}