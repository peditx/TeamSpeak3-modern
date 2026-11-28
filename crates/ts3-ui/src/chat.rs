//! Chat view component - displays channel/server chat messages

use gpui::{
    div, px, px2, px4, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
    KeyDownEvent, keystroke,
};
use ts3_core::types::{ChatMessage, MessageTarget, ThemeColors, Density};
use crate::components::*;

pub struct ChatView {
    theme: crate::theme::Theme,
    messages: Vec<ChatMessage>,
    my_client_id: Option<u64>,
    input_text: String,
    input_focus_handle: FocusHandle,
}

impl ChatView {
    pub fn new(theme: crate::theme::Theme) -> Self {
        Self {
            theme,
            messages: Vec::new(),
            my_client_id: None,
            input_text: String::new(),
            input_focus_handle: FocusHandle::new(),
        }
    }

    pub fn set_messages(&mut self, messages: Vec<ChatMessage>) {
        self.messages = messages;
    }

    pub fn set_my_client_id(&mut self, id: u64) {
        self.my_client_id = Some(id);
    }

    pub fn set_input_text(&mut self, text: String) {
        self.input_text = text;
    }

    pub fn input_text(&self) -> &str {
        &self.input_text
    }
}

impl Render for ChatView {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let messages = self.messages.clone();
        let theme = self.theme.colors.clone();
        let density = self.theme.density;
        let current_channel = None; // Would come from app state
        let my_client_id = self.my_client_id;

        let padding = match density {
            Density::Compact => px4(),
            Density::Comfortable => px8(),
            Density::Spacious => px12(),
        };

        div()
            .id("chat-view")
            .flex()
            .flex_col()
            .flex_1()
            .bg(theme.bg_primary)
            .border_t_1()
            .border_color(theme.border)
            .child(
                // Chat header
                div()
                    .id("chat-header")
                    .px(padding)
                    .py(px8())
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        h3(if current_channel.is_some() {
                            "Channel Chat"
                        } else {
                            "Server Chat"
                        })
                        .text_color(theme.fg_primary)
                    )
            )
            .child(
                // Messages area
                div()
                    .id("chat-messages")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_y_auto()
                    .px(padding)
                    .py(padding)
                    .gap_2()
                    .children(messages.into_iter().map(|msg| {
                        ChatMessageItem::new(msg, my_client_id, theme, density)
                    }))
            )
            .child(
                // Input area
                div()
                    .id("chat-input-area")
                    .px(padding)
                    .py(px8())
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .child(
                        TextInput::new(&mut self.input_text)
                            .placeholder("Type a message...")
                            .focus_handle(FocusHandle::new())
                            .on_submit(move |text, cx| {
                                if !text.is_empty() {
                                    // Send message
                                }
                            })
                            .flex_1()
                    )
                    .child(
                        Button::new("Send")
                            .variant(ButtonVariant::Primary)
                            .on_click(move |_, cx| {
                                let text = self.input_text.clone();
                                if !text.trim().is_empty() {
                                    // Send message
                                }
                            })
                    )
            )
    }
}

impl Focusable for ChatView {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        FocusHandle::new()
    }
}

/// Chat message item
struct ChatMessageItem {
    message: ChatMessage,
    is_self: bool,
    theme: ThemeColors,
    density: Density,
}

impl ChatMessageItem {
    fn new(message: ChatMessage, my_client_id: Option<u64>, theme: ThemeColors, density: Density) -> Self {
        let is_self = my_client_id == Some(message.sender_id);
        Self { message, is_self, theme, density }
    }
}

impl Render for ChatMessageItem {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let theme = self.theme;
        let msg = &self.message;
        let is_self = self.is_self;

        div()
            .id(format!("chat-msg-{}", msg.id))
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        // Sender name
                        span(&msg.sender_name)
                            .text_size(px11())
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if is_self { theme.accent } else { theme.fg_secondary })
                    )
                    .child(
                        // Target indicator
                        match msg.target_mode {
                            MessageTarget::Server => span("[Server]")
                                .text_size(px9())
                                .text_color(theme.fg_muted),
                            MessageTarget::Channel => span("[Channel]")
                                .text_size(px9())
                                .text_color(theme.fg_muted),
                            MessageTarget::Private => span("[Private]")
                                .text_size(px9())
                                .text_color(rgb(0xe0af68)),
                        }
                    )
                    .child(
                        // Timestamp
                        span(msg.timestamp.format("%H:%M").to_string())
                            .text_size(px9())
                            .text_color(theme.fg_muted)
                    )
            )
            .child(
                // Message content
                div()
                    .ml(px4())
                    .child(
                        span(&msg.content)
                            .text_size(px13())
                            .text_color(theme.fg_primary)
                            .wrap_text()
                    )
            )
    }
}
