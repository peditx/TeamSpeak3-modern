//! Channel tree component - displays server/channel hierarchy

use gpui::{
    div, px, px2, px4, px8, px12, px16, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
    ClickEvent, MouseButton,
};
use ts3_core::types::{Channel, ConnectionState, ThemeColors, Density};
use crate::components::*;

pub struct ChannelTree {
    theme: crate::theme::Theme,
    expanded_channels: std::collections::HashSet<u64>,
    selected_channel: Option<u64>,
    on_select: Option<Box<dyn Fn(u64, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
    on_toggle: Option<Box<dyn Fn(u64, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl ChannelTree {
    pub fn new(theme: crate::theme::Theme) -> Self {
        Self {
            theme,
            expanded_channels: std::collections::HashSet::new(),
            selected_channel: None,
            on_select: None,
            on_toggle: None,
        }
    }

    pub fn on_select(mut self, f: impl Fn(u64, &mut gpui::Window, &mut gpui::AppContext) + 'static) -> Self {
        self.on_select = Some(Box::new(f));
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(u64, &mut gpui::Window, &mut gpui::AppContext) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    pub fn set_selected(&mut self, channel_id: u64) {
        self.selected_channel = Some(channel_id);
    }

    pub fn set_expanded(&mut self, channel_id: u64, expanded: bool) {
        if expanded {
            self.expanded_channels.insert(channel_id);
        } else {
            self.expanded_channels.remove(&channel_id);
        }
    }

    fn get_theme(&self) -> crate::theme::ThemeColors {
        self.theme.colors.clone()
    }

    fn get_density(&self) -> crate::theme::Density {
        self.theme.density
    }
}

impl Render for ChannelTree {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let theme = self.get_theme();
        let density = self.get_density();
        
        // Build channel tree (parent -> children)
        let mut roots = Vec::new();
        let mut children_map: std::collections::HashMap<Option<u64>, Vec<Channel>> = std::collections::HashMap::new();

        for channel in &self.channels {
            children_map.entry(channel.parent_id).or_default().push(channel.clone());
        }

        // Sort by order
        for list in children_map.values_mut() {
            list.sort_by_key(|c| c.order);
        }

        if let Some(root_channels) = children_map.get(&None) {
            roots = root_channels.clone();
        }

        let padding = match density {
            Density::Compact => px4(),
            Density::Comfortable => px8(),
            Density::Spacious => px12(),
        };

        div()
            .id("channel-tree")
            .flex()
            .flex_col()
            .w(px280())
            .bg(theme.bg_secondary)
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .id("channel-tree-header")
                    .px(padding)
                    .py(px8())
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        h3("Channels")
                            .text_color(theme.fg_primary)
                    )
                    .child(
                        ConnectionIndicator::new(ConnectionState::Authenticated)
                    )
            )
            .child(
                div()
                    .id("channel-tree-content")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_y_auto()
                    .px(px4())
                    .py(px4())
                    .children(roots.into_iter().map(|channel| {
                        Self::render_channel(
                            channel,
                            &children_map,
                            0,
                            None, // selected_channel
                            theme,
                            density,
                            self.expanded_channels.clone(),
                            self.selected_channel.clone(),
                        )
                    }))
            )
    }
}

impl ChannelTree {
    fn render_channel(
        channel: Channel,
        children_map: &std::collections::HashMap<Option<u64>, Vec<Channel>>,
        depth: usize,
        selected_channel: Option<u64>,
        theme: crate::theme::ThemeColors,
        density: crate::theme::Density,
        expanded_channels: std::collections::HashSet<u64>,
        selected_channel_state: Option<u64>,
    ) -> impl IntoElement {
        let is_expanded = expanded_channels.contains(&channel.id);
        let is_selected = selected_channel == Some(channel.id);
        let has_children = children_map.get(&Some(channel.id)).map(|c| !c.is_empty()).unwrap_or(false);

        let indent = px16() * depth as f32;
        let item_height = match density {
            Density::Compact => px24(),
            Density::Comfortable => px32(),
            Density::Spacious => px40(),
        };

        let children = children_map.get(&Some(channel.id)).cloned().unwrap_or_default();

        div()
            .id(format!("channel-{}", channel.id))
            .flex()
            .flex_col()
            .pl(indent)
            .child(
                ChannelItem::new(
                    channel.clone(),
                    is_expanded,
                    is_selected,
                    has_children,
                    theme,
                    density,
                )
            )
            .when(is_expanded && !children.is_empty(), |this| {
                this.children(children.into_iter().map(|child| {
                    Self::render_channel(
                        child,
                        &std::collections::HashMap::new(),
                        depth + 1,
                        None,
                        theme,
                        density,
                        std::collections::HashSet::new(),
                        None,
                    )
                }))
            })
    }
}

impl Focusable for ChannelTree {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        FocusHandle::new(cx)
    }
}

/// Individual channel item
struct ChannelItem {
    channel: Channel,
    is_expanded: bool,
    is_selected: bool,
    has_children: bool,
    theme: crate::theme::ThemeColors,
    density: crate::theme::Density,
}

impl ChannelItem {
    fn new(
        channel: Channel,
        is_expanded: bool,
        is_selected: bool,
        has_children: bool,
        theme: crate::theme::ThemeColors,
        density: crate::theme::Density,
    ) -> Self {
        Self {
            channel,
            is_expanded,
            is_selected,
            has_children,
            theme,
            density,
        }
    }
}

impl Render for ChannelItem {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let density = self.density;
        let item_height = match density {
            Density::Compact => px24(),
            Density::Comfortable => px32(),
            Density::Spacious => px40(),
        };

        let is_selected = self.is_selected;
        let is_expanded = self.is_expanded;
        let has_children = self.has_children;
        let theme = self.theme;

        let channel_id = self.channel.id;
        let channel_name = self.channel.name.clone();
        let current_clients = self.channel.current_clients;
        let max_clients = self.channel.max_clients;
        let codec = self.channel.codec;
        let password = self.channel.password.is_some();

        div()
            .id(format!("channel-item-{}", channel_id))
            .flex()
            .items_center()
            .h(item_height)
            .px(px8())
            .rounded_md()
            .bg(if is_selected {
                rgb(0x7aa2f7).alpha(0.2)
            } else {
                transparent
            })
            .text_color(if is_selected {
                rgb(0x7aa2f7)
            } else {
                theme.fg_primary
            })
            .on_mouse_down(MouseButton::Left, move |_, cx| {
                // Select channel
            })
            .on_click(move |_, cx| {
                if has_children {
                    // Toggle expanded
                } else {
                    // Select channel
                }
            })
            .child(
                // Expand/collapse icon or spacer
                div()
                    .w(px16())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        if has_children {
                            Icon::new(if is_expanded { "chevron-down" } else { "chevron-right" })
                                .size(px14())
                                .text_color(theme.fg_muted)
                        } else {
                            div().w(px16())
                        }
                    )
            )
            .child(
                // Channel icon
                div()
                    .w(px20())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(match codec {
                            ts3_core::types::Codec::OpusVoice | ts3_core::types::Codec::OpusMusic => "volume-2",
                            _ => "volume-1",
                        })
                        .size(px16())
                        .text_color(if password { theme.fg_muted } else { theme.fg_secondary })
                    )
            )
            .child(
                // Channel name
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        span(channel_name)
                            .text_size(match density {
                                Density::Compact => px11(),
                                Density::Comfortable => px13(),
                                Density::Spacious => px15(),
                            })
                            .font_weight(if is_selected { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                    )
                    .when(current_clients > 0 || max_clients > 0, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    Icon::new("users")
                                        .size(px10())
                                        .text_color(theme.fg_muted)
                                )
                                .child(
                                    span(format!("{}{}",
                                        current_clients,
                                        if max_clients > 0 { format!("/{}", max_clients) } else { "".to_string() }
                                    ))
                                    .text_size(px10())
                                    .text_color(theme.fg_muted)
                                )
                        )
                    })
                    .when(password, |this| {
                        this.child(
                            Icon::new("lock")
                                .size(px10())
                                .text_color(theme.fg_muted)
                        )
                    })
            )
    }
}

/// Connection state indicator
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
