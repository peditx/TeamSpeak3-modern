//! Server rail - left sidebar with server list

use gpui::{
    div, px, px2, px4, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
    MouseButton,
};
use ts3_core::types::{ServerInfo, ConnectionState, ThemeColors};
use crate::components::*;

pub struct ServerRail {
    theme: crate::theme::Theme,
    servers: Vec<ServerInfo>,
    active_server: Option<uuid::Uuid>,
    connection_state: ConnectionState,
}

impl ServerRail {
    pub fn new(theme: crate::theme::Theme) -> Self {
        Self {
            theme,
            servers: Vec::new(),
            active_server: None,
            connection_state: ConnectionState::Disconnected,
        }
    }

    pub fn set_servers(&mut self, servers: Vec<ServerInfo>) {
        self.servers = servers;
    }

    pub fn set_active_server(&mut self, id: Option<uuid::Uuid>) {
        self.active_server = id;
    }

    pub fn set_connection_state(&mut self, state: ConnectionState) {
        self.connection_state = state;
    }
}

impl Render for ServerRail {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let servers = self.servers.clone();
        let active_server = self.active_server;
        let theme = self.theme.colors.clone();
        let connection_state = self.connection_state;

        div()
            .id("server-rail")
            .flex()
            .flex_col()
            .w(px64())
            .bg(theme.bg_secondary)
            .border_r_1()
            .border_color(theme.border)
            .child(
                // Add server button
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px56())
                    .child(
                        Button::new("+")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Large)
                            .on_click(move |_, _| {
                                // Open connect dialog
                            })
                    )
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_y_auto()
                    .px(px4())
                    .children(servers.iter().map(|server| {
                        ServerItem::new(
                            server.clone(),
                            active_server == Some(server.id),
                            connection_state,
                            theme,
                        )
                    }))
            )
            .child(
                // Bottom status
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px56())
                    .border_t_1()
                    .border_color(theme.border)
                    .child(
                        ConnectionIndicator::new(connection_state)
                    )
            )
    }
}

impl Focusable for ServerRail {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        FocusHandle::new()
    }
}

/// Individual server item in the rail
struct ServerItem {
    server: ServerInfo,
    is_active: bool,
    connection_state: ConnectionState,
    theme: ThemeColors,
}

impl ServerItem {
    fn new(server: ServerInfo, is_active: bool, connection_state: ConnectionState, theme: ThemeColors) -> Self {
        Self { server, is_active, connection_state, theme }
    }
}

impl Render for ServerItem {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let is_connected = self.is_active && matches!(self.connection_state, ConnectionState::Authenticated | ConnectionState::Connected);
        let has_unread = false; // Would track unread messages

        div()
            .id(format!("server-{}", self.server.id))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w(px56())
            .h(px56())
            .rounded_md()
            .bg(if self.is_active {
                self.theme.accent.opacity(0.2)
            } else {
                transparent
            })
            .border_2()
            .border_color(if self.is_active {
                self.theme.accent
            } else {
                transparent
            })
            .cursor_pointer()
            .on_click(move |_, _| {
                // Switch to this server
            })
            .child(
                // Server icon/initial
                div()
                    .w(px36())
                    .h(px36())
                    .rounded_full()
                    .bg(if is_connected { self.theme.accent } else { self.theme.bg_tertiary })
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        span(self.server.name.chars().next().unwrap_or('?').to_uppercase())
                            .text_size(px16())
                            .font_weight(FontWeight::BOLD)
                            .text_color(if is_connected { self.theme.bg_primary } else { self.theme.fg_secondary })
                    )
            )
            .when(has_unread, |this| {
                this.child(
                    div()
                        .absolute()
                        .top_px(4.0)
                        .right_px(4.0)
                        .w(px8())
                        .h(px8())
                        .rounded_full()
                        .bg(rgb(0xf7768e))
                )
            })
    }
}

/// Connection state indicator (reused from channel_tree)
struct ConnectionIndicator {
    state: ConnectionState,
}

impl ConnectionIndicator {
    fn new(state: ConnectionState) -> Self {
        Self { state }
    }
}

impl Render for ConnectionIndicator {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let (color, text) = match self.state {
            ConnectionState::Disconnected => (rgb(0xf7768e), "Disconnected"),
            ConnectionState::Connecting => (rgb(0xe0af68), "Connecting..."),
            ConnectionState::Connected => (rgb(0x9ece6a), "Connected"),
            ConnectionState::Authenticating => (rgb(0xe0af68), "Authenticating..."),
            ConnectionState::Authenticated => (rgb(0x9ece6a), "Authenticated"),
            ConnectionState::Reconnecting => (rgb(0xe0af68), "Reconnecting..."),
            ConnectionState::Failed(_) => (rgb(0xf7768e), "Failed"),
        };

        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .w(px8())
                    .h(px8())
                    .rounded_full()
                    .bg(color)
            )
            .child(
                span(text)
                    .text_size(px11())
                    .text_color(color)
            )
    }
}
