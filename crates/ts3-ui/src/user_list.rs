//! User list component - displays users in the current channel

use gpui::{
    div, px, px2, px4, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
};
use ts3_core::types::{User, ThemeColors, Density, Platform};
use crate::components::*;

pub struct UserList {
    theme: crate::theme::Theme,
    users: Vec<User>,
    my_client_id: Option<u64>,
}

impl UserList {
    pub fn new(theme: crate::theme::Theme) -> Self {
        Self {
            theme,
            users: Vec::new(),
            my_client_id: None,
        }
    }

    pub fn set_users(&mut self, users: Vec<User>) {
        self.users = users;
    }

    pub fn set_my_client_id(&mut self, id: u64) {
        self.my_client_id = Some(id);
    }
}

impl Render for UserList {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let theme = self.theme.colors.clone();
        let density = self.theme.density;

        let padding = match density {
            Density::Compact => px4(),
            Density::Comfortable => px8(),
            Density::Spacious => px12(),
        };
        let item_height = match density {
            Density::Compact => px28(),
            Density::Comfortable => px36(),
            Density::Spacious => px44(),
        };

        div()
            .id("user-list")
            .flex()
            .flex_col()
            .w(px240())
            .bg(theme.bg_secondary)
            .border_l_1()
            .border_color(theme.border)
            .child(
                div()
                    .id("user-list-header")
                    .px(padding)
                    .py(px8())
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        h3(format!("Users ({})", self.users.len()))
                            .text_color(theme.fg_primary)
                    )
            )
            .child(
                div()
                    .id("user-list-content")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .overflow_y_auto()
                    .px(px4())
                    .py(px4())
                    .children(self.users.iter().map(|user| {
                        UserItem::new(user.clone(), self.my_client_id, theme, density)
                    }))
            )
    }
}

impl Focusable for UserList {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        FocusHandle::new()
    }
}

/// Individual user item
struct UserItem {
    user: User,
    is_self: bool,
    theme: crate::theme::ThemeColors,
    density: Density,
}

impl UserItem {
    fn new(user: User, my_client_id: Option<u64>, theme: crate::theme::ThemeColors, density: Density) -> Self {
        let is_self = my_client_id == Some(user.id);
        Self { user, is_self, theme, density }
    }
}

impl Render for UserItem {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let item_height = match self.density {
            Density::Compact => px28(),
            Density::Comfortable => px36(),
            Density::Spacious => px44(),
        };

        let theme = self.theme;
        let user = &self.user;
        let is_self = self.is_self;

        // Status color
        let status_color = if user.is_talking {
            theme.speaking
        } else if user.is_muted || user.is_self_muted {
            theme.muted
        } else if user.is_deafened || user.is_self_deafened {
            theme.deafened
        } else if user.is_priority_speaker {
            theme.priority_speaker
        } else {
            theme.online
        };

        div()
            .id(format!("user-{}", user.id))
            .flex()
            .items_center()
            .h(item_height)
            .px(px8())
            .gap_2()
            .rounded_md()
            .bg(if is_self {
                theme.accent.opacity(0.1)
            } else {
                transparent
            })
            .child(
                // Avatar
                div()
                    .w(item_height - px4())
                    .h(item_height - px4())
                    .rounded_full()
                    .bg(theme.accent.opacity(0.2))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        span(user.nickname.chars().next().unwrap_or('?').to_uppercase())
                            .text_size(match self.density {
                                Density::Compact => px11(),
                                Density::Comfortable => px14(),
                                Density::Spacious => px16(),
                            })
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.accent)
                    )
            )
            .child(
                // User info
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .min_w(px0())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                span(&user.nickname)
                                    .text_size(match self.density {
                                        Density::Compact => px11(),
                                        Density::Comfortable => px13(),
                                        Density::Spacious => px15(),
                                    })
                                    .font_weight(if is_self { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                                    .text_color(theme.fg_primary)
                                    .truncate()
                            )
                            .when(user.is_priority_speaker, |this| {
                                this.child(
                                    Icon::new("star")
                                        .size(px10())
                                        .text_color(theme.priority_speaker)
                                )
                            })
                            .when(is_self, |this| {
                                this.child(
                                    span("(You)")
                                        .text_size(px10())
                                        .text_color(theme.fg_muted)
                                )
                            })
                    )
                    .when(user.away_message.is_some(), |this| {
                        this.child(
                            span(user.away_message.as_ref().unwrap())
                                .text_size(px10())
                                .text_color(theme.fg_muted)
                                .truncate()
                        )
                    })
            )
            .child(
                // Status indicators
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        // Speaking/muted/deafened indicator
                        div()
                            .w(px8())
                            .h(px8())
                            .rounded_full()
                            .bg(status_color)
                    )
                    .when(user.is_muted || user.is_self_muted, |this| {
                        this.child(
                            Icon::new("mic-off")
                                .size(px12())
                                .text_color(theme.muted)
                        )
                    })
                    .when(user.is_deafened || user.is_self_deafened, |this| {
                        this.child(
                            Icon::new("headphones-off")
                                .size(px12())
                                .text_color(theme.deafened)
                        )
                    })
                    .when(user.is_recording, |this| {
                        this.child(
                            Icon::new("record")
                                .size(px10())
                                .text_color(rgb(0xf7768e))
                        )
                    })
            )
    }
}
