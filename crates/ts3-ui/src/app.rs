//! Main TS3 Application with GPUI

use gpui::{
    div, px, px2, px4, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
    KeyDownEvent, keystroke,
};
use ts3_core::types::*;
use ts3_core::client::{ClientBuilder, Backend, Ts3Client, ConnectConfig, ClientEvent};
use ts3_audio::{AudioEngine, AudioConfig, SoundPackManager, SoundEvent};

use crate::channel_tree::ChannelTree;
use crate::user_list::UserList;
use crate::chat::ChatView;
use crate::settings::SettingsPanel;
use crate::server_rail::ServerRail;
use crate::theme::{Theme, THEMES, ThemeColors, Density};
use crate::components::*;

/// Main TS3 Application state
pub struct Ts3App {
    theme: Theme,
    settings: AppSettings,
    client: Option<Box<dyn Ts3Client>>,
    audio_engine: Option<AudioEngine>,
    soundpack_manager: SoundPackManager,
    servers: Vec<ServerInfo>,
    active_server: Option<uuid::Uuid>,
    connection_state: ConnectionState,
    current_channel: Option<u64>,
    channels: Vec<Channel>,
    users: Vec<User>,
    chat_messages: Vec<ChatMessage>,
    my_client_id: Option<u64>,
    settings_panel: SettingsPanel,
    show_connect_dialog: bool,
    connect_config: ConnectConfig,
}

impl Default for Ts3App {
    fn default() -> Self {
        let settings = AppSettings::default();
        let theme = Theme::new(ThemeColors::tokyo_night(), Density::Comfortable);

        let connect_config = ConnectConfig {
            server: ServerInfo {
                id: uuid::Uuid::new_v4(),
                name: "New Server".to_string(),
                host: "localhost".to_string(),
                port: 9987,
                password: None,
                nickname: "peditx".to_string(),
                identity_id: IdentityId::new(),
                created_at: chrono::Utc::now(),
                last_connected: None,
            },
            voice_settings: VoiceSettings::default(),
        };

        let soundpack_manager = SoundPackManager::new();

        Self {
            theme,
            settings: settings.clone(),
            client: None,
            audio_engine: None,
            soundpack_manager,
            servers: Vec::new(),
            active_server: None,
            connection_state: ConnectionState::Disconnected,
            current_channel: None,
            channels: Vec::new(),
            users: Vec::new(),
            chat_messages: Vec::new(),
            my_client_id: None,
            settings_panel: SettingsPanel::new(Theme::new(ThemeColors::tokyo_night(), Density::Comfortable), settings),
            show_connect_dialog: false,
            connect_config,
        }
    }
}

impl Ts3App {
    pub fn new(cx: &mut gpui::AppContext) -> Self {
        // Initialize audio engine
        let audio_config = AudioConfig::default();
        let audio_engine = AudioEngine::new(audio_config).ok();

        // Initialize client
        let client = ClientBuilder::new().with_tsclient_rs().build();

        let mut app = Self::default();
        app.audio_engine = audio_engine;
        app.client = Some(client);
        app
    }

    fn connect(&mut self) {
        if let Some(client) = &mut self.client {
            let config = self.connect_config.clone();
            let mut client = std::mem::take(&mut self.client).unwrap();

            tokio::spawn(async move {
                if let Err(e) = client.connect(config).await {
                    eprintln!("Connection failed: {}", e);
                }
            });

            self.client = Some(client);
        }
    }

    fn disconnect(&mut self) {
        if let Some(mut client) = self.client.take() {
            tokio::spawn(async move {
                let _ = client.disconnect().await;
            });
        }

        self.connection_state = ConnectionState::Disconnected;
        self.active_server = None;
        self.channels.clear();
        self.users.clear();
        self.chat_messages.clear();
        self.my_client_id = None;
    }

    fn handle_events(&mut self) {
        if let Some(client) = &mut self.client {
            if let Ok(mut rx) = client.subscribe() {
                while let Ok(event) = rx.try_recv() {
                    match event {
                        ClientEvent::ConnectionStateChanged(state) => {
                            self.connection_state = state;
                        }
                        ClientEvent::ServerInfo(info) => {
                            // Update server info
                        }
                        ClientEvent::ChannelList(list) => {
                            self.channels = list;
                        }
                        ClientEvent::ChannelCreated(ch) => {
                            self.channels.push(ch);
                        }
                        ClientEvent::ChannelUpdated(ch) => {
                            if let Some(idx) = self.channels.iter().position(|c| c.id == ch.id) {
                                self.channels[idx] = ch;
                            }
                        }
                        ClientEvent::ChannelDeleted(id) => {
                            self.channels.retain(|c| c.id != id);
                        }
                        ClientEvent::UserJoined(user) => {
                            self.users.push(user);
                        }
                        ClientEvent::UserLeft(id) => {
                            self.users.retain(|u| u.id != id);
                        }
                        ClientEvent::UserUpdated(user) => {
                            if let Some(idx) = self.users.iter().position(|u| u.id == user.id) {
                                self.users[idx] = user;
                            }
                        }
                        ClientEvent::UserTalkingState(id, talking) => {
                            if let Some(idx) = self.users.iter().position(|u| u.id == id) {
                                self.users[idx].is_talking = talking;
                            }
                        }
                        ClientEvent::MessageReceived(msg) => {
                            self.chat_messages.push(msg);
                        }
                        ClientEvent::PokeReceived { from, message } => {
                            // Play poke sound
                            if let Some(engine) = &self.audio_engine {
                                let _ = engine.play_sound(SoundEvent::PokeReceived);
                            }
                        }
                        ClientEvent::Error(e) => {
                            eprintln!("Client error: {}", e);
                        }
                    }
                }
            }
        }
    }
}

impl gpui::App for Ts3App {
    fn update(&mut self, cx: &mut gpui::AppContext) {
        self.handle_events();
        self.theme.apply(cx);

        // Top panel - menu bar
        gpui::TopBottomPanel::top("menu_bar").show(cx, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Connect").clicked() {
                        self.show_connect_dialog = true;
                        ui.close_menu();
                    }
                    if ui.button("Disconnect").clicked() {
                        self.disconnect();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Settings").clicked() {
                        self.settings_panel.open();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        std::process::exit(0);
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Next Server").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("Previous Server").clicked() {
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Toggle Mute").clicked() {
                        if let Some(client) = &mut self.client {
                            let _ = client.set_self_mute(true);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Toggle Deafen").clicked() {
                        if let Some(client) = &mut self.client {
                            let _ = client.set_self_deafen(true);
                        }
                        ui.close_menu();
                    }
                });

                ui.with_layout(gpui::Layout::right_to_left(gpui::Align::Center), |ui| {
                    // Connection status
                    let (color, text) = match self.connection_state {
                        ConnectionState::Disconnected => (gpui::rgb(0xf7768e), "Disconnected"),
                        ConnectionState::Connecting => (gpui::rgb(0xe0af68), "Connecting..."),
                        ConnectionState::Connected => (gpui::rgb(0x9ece6a), "Connected"),
                        ConnectionState::Authenticating => (gpui::rgb(0xe0af68), "Authenticating..."),
                        ConnectionState::Authenticated => (gpui::rgb(0x9ece6a), "Authenticated"),
                        ConnectionState::Reconnecting => (gpui::rgb(0xe0af68), "Reconnecting..."),
                        ConnectionState::Failed(_) => (gpui::rgb(0xf7768e), "Failed"),
                    };

                    ui.horizontal(|ui| {
                        ui.painter().circle_filled(ui.next_widget_position() + gpui::vec2(4.0, 4.0), 4.0, color);
                        ui.label(text);
                    });
                });
            });

        // Left panel - server rail
        gpui::SidePanel::left("server_rail")
            .exact_width(gpui::px(64.0))
            .resizable(false)
            .show(cx, |ui| {
                let mut rail = ServerRail::new(self.theme.clone());
                rail.set_servers(self.servers.clone());
                rail.set_active_server(self.active_server);
                rail.set_connection_state(self.connection_state);
                rail.ui(ui);
            });

        // Right panel - user list
        gpui::SidePanel::right("user_list")
            .exact_width(gpui::px(240.0))
            .resizable(true)
            .default_width(gpui::px(240.0))
            .show(cx, |ui| {
                let mut user_list = UserList::new(self.theme.clone());
                user_list.set_users(self.users.clone());
                user_list.set_my_client_id(self.my_client_id);
                user_list.ui(ui);
            });

        // Bottom panel - chat
        gpui::TopBottomPanel::bottom("chat_panel")
            .exact_height(gpui::px(150.0))
            .resizable(true)
            .show(cx, |ui| {
                let mut chat = ChatView::new(self.theme.clone());
                chat.set_messages(self.chat_messages.clone());
                chat.set_my_client_id(self.my_client_id);
                chat.ui(ui);
            });

        // Central panel - channel tree
        gpui::CentralPanel::default().show(cx, |ui| {
            let mut tree = ChannelTree::new(self.theme.clone());
            tree.ui(ui);
        });

        // Settings window
        self.settings_panel.ui(cx);

        // Connect dialog
        if self.show_connect_dialog {
            gpui::Window::new("Connect to Server")
                .open(&mut self.show_connect_dialog)
                .resizable(false)
                .default_width(gpui::px(400.0))
                .show(cx, |ui| {
                    ui.heading("Connect to TeamSpeak Server");
                    ui.add_space(gpui::px(16.0));

                    ui.horizontal(|ui| {
                        ui.label("Server Name:");
                        ui.text_edit_singleline(&mut self.connect_config.server.name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Host:");
                        ui.text_edit_singleline(&mut self.connect_config.server.host);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Port:");
                        ui.add(gpui::DragValue::new(&mut self.connect_config.server.port).speed(1.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Nickname:");
                        ui.text_edit_singleline(&mut self.connect_config.server.nickname);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Password:");
                        ui.add(gpui::TextEdit::singleline(&mut self.connect_config.server.password.unwrap_or_default()).password(true));
                    });

                    ui.add_space(gpui::px(16.0));
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.show_connect_dialog = false;
                        }
                        if ui.add(gpui::Button::new("Connect").fill(ui.style().visuals.selection.bg_fill)).clicked() {
                            self.connect();
                            self.show_connect_dialog = false;
                        }
                    });
                });
        }

        // PTT handling
        cx.input(|i| {
            if i.key_pressed(gpui::Key::Space) {
                if let Some(client) = &mut self.client {
                    let _ = client.start_transmission();
                }
            }
            if i.key_released(gpui::Key::Space) {
                if let Some(client) = &mut self.client {
                    let _ = client.stop_transmission();
                }
            }
            if i.key_pressed(gpui::Key::M) {
                if let Some(client) = &mut self.client {
                    let _ = client.set_self_mute(true);
                }
            }
            if i.key_pressed(gpui::Key::D) {
                if let Some(client) = &mut self.client {
                    let _ = client.set_self_deafen(true);
                }
            }
        });
    }
}
