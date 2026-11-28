//! Reusable GPUI components

use gpui::{
    div, px, px2, px4, px6, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, Styled, Widget,
    Corner, Flex, Gap, Size, Window, WindowOptions, FontWeight,
    FontId, FontFamily, SharedString, Rgba, Color,
    KeyDownEvent, MouseButton, MouseMoveEvent, ClickEvent,
};
use std::sync::Arc;
use std::ops::Deref;

// ============================================================================
// Button Component
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
}

pub struct Button {
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
    icon: Option<SharedString>,
}

impl Button {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ButtonSize::Medium,
            disabled: false,
            on_click: None,
            icon: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::AppContext) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl Render for Button {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let (bg_color, text_color, hover_bg, border_color) = match self.variant {
            ButtonVariant::Primary => (
                cx.theme().colors().accent,
                cx.theme().colors().fg_primary.on_accent(),
                cx.theme().colors().accent_hover,
                cx.theme().colors().accent,
            ),
            ButtonVariant::Secondary => (
                cx.theme().colors().bg_tertiary,
                cx.theme().colors().fg_primary,
                cx.theme().colors().border,
                cx.theme().colors().border,
            ),
            ButtonVariant::Ghost => (
                gpui::transparent_black(),
                cx.theme().colors().fg_secondary,
                cx.theme().colors().bg_tertiary,
                gpui::transparent_black(),
            ),
            ButtonVariant::Danger => (
                cx.theme().colors().muted,
                cx.theme().colors().fg_primary.on_accent(),
                cx.theme().colors().muted.lighter(0.2),
                cx.theme().colors().muted,
            ),
        };

        let (height, padding_x, text_size) = match self.size {
            ButtonSize::Small => (px24(), px8(), 11.0),
            ButtonSize::Medium => (px32(), px16(), 13.0),
            ButtonSize::Large => (px40(), px20(), 14.0),
        };

        let mut button = div()
            .id("button")
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(height)
            .px(padding_x)
            .rounded_md()
            .bg(if self.disabled { bg_color.alpha(0.5) } else { bg_color })
            .text_color(if self.disabled { text_color.alpha(0.5) } else { text_color })
            .border_1()
            .border_color(border_color)
            .cursor_pointer()
            .when(!self.disabled, |this| {
                this.on_mouse_enter(move |_, _, cx| {
                    // Hover effect handled by CSS
                })
                .on_mouse_leave(move |_, _, cx| {})
                .on_click(move |e, window, cx| {
                    if let Some(handler) = &self.on_click {
                        handler(e, window, cx);
                    }
                })
            });

        if let Some(icon) = &self.icon {
            button = button.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px16())
                    .child(icon.clone())
            );
        }

        button.child(
            div()
                .flex()
                .items_center()
                .child(self.label.clone())
                .text_size(px(text_size))
                .font_weight(FontWeight::MEDIUM)
        )
    }
}

// ============================================================================
// Icon Button
// ============================================================================

pub struct IconButton {
    icon: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl IconButton {
    pub fn new(icon: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Medium,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::AppContext) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Render for IconButton {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let size_px = match self.size {
            ButtonSize::Small => px24(),
            ButtonSize::Medium => px32(),
            ButtonSize::Large => px40(),
        };

        let (bg_color, text_color, hover_bg) = match self.variant {
            ButtonVariant::Primary => (
                cx.theme().colors().accent,
                cx.theme().colors().fg_primary.on_accent(),
                cx.theme().colors().accent_hover,
            ),
            ButtonVariant::Secondary => (
                cx.theme().colors().bg_tertiary,
                cx.theme().colors().fg_primary,
                cx.theme().colors().bg_tertiary.lighter(0.2),
            ),
            ButtonVariant::Ghost => (
                gpui::transparent_black(),
                cx.theme().colors().fg_secondary,
                cx.theme().colors().bg_tertiary,
            ),
            ButtonVariant::Danger => (
                cx.theme().colors().muted,
                cx.theme().colors().fg_primary.on_accent(),
                cx.theme().colors().muted.lighter(0.2),
            ),
        };

        div()
            .flex()
            .items_center()
            .justify_center()
            .w(size_px)
            .h(size_px)
            .rounded_md()
            .bg(bg_color)
            .text_color(text_color)
            .cursor_pointer()
            .on_click(move |e, window, cx| {
                if let Some(handler) = &self.on_click {
                    handler(e, window, cx);
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h_full()
                    .child(self.icon.clone())
            )
    }
}

// ============================================================================
// Text Input Component
// ============================================================================

pub struct TextInput {
    value: SharedString,
    placeholder: Option<SharedString>,
    focus_handle: FocusHandle,
    on_submit: Option<Box<dyn Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
    on_change: Option<Box<dyn Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl TextInput {
    pub fn new(value: &mut SharedString) -> Self {
        Self {
            value: value.clone(),
            placeholder: None,
            focus_handle: FocusHandle::new(),
            on_submit: None,
            on_change: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = handle;
        self
    }

    pub fn on_submit(
        mut self,
        handler: impl Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static,
    ) -> Self {
        self.on_submit = Some(Box::new(handler));
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let value = self.value.clone();
        let placeholder = self.placeholder.clone();

        div()
            .id("text-input")
            .flex_1()
            .px(px12())
            .py(px8())
            .bg(cx.theme().colors().bg_tertiary)
            .border_1()
            .border_color(cx.theme().colors().border)
            .rounded_md()
            .focus_handle(self.focus_handle.clone())
            .on_key_down(move |e: &KeyDownEvent, cx| {
                if e.key == gpui::Key::Enter {
                    if let Some(handler) = &self.on_submit {
                        handler(value.clone(), window, cx);
                    }
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h_full()
                    .child(
                        div()
                            .flex_1()
                            .child(
                                gpui::text_input(&self.value, cx)
                                    .placeholder(self.placeholder.clone().unwrap_or_default())
                            )
                    )
            )
    }
}

// ============================================================================
// Heading Components
// ============================================================================

pub fn h1(text: impl Into<SharedString>) -> impl IntoElement {
    div().child(div().child(text.into()).text_size(px28()).font_weight(FontWeight::BOLD))
}

pub fn h2(text: impl Into<SharedString>) -> impl IntoElement {
    div().child(div().child(text.into()).text_size(px22()).font_weight(FontWeight::BOLD))
}

pub fn h3(text: impl Into<SharedString>) -> impl IntoElement {
    div().child(div().child(text.into()).text_size(px16()).font_weight(FontWeight::MEDIUM))
}

/// Divider
pub fn divider() -> impl IntoElement {
    div().h(px1()).bg(rgb(0x292e42)).w_full()
}

/// Spacer
pub fn spacer() -> impl IntoElement {
    div().flex_1()
}

/// Badge
pub struct Badge {
    text: SharedString,
    variant: BadgeVariant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Primary,
    Success,
    Warning,
    Danger,
}

impl Badge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::Default,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Render for Badge {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let (bg, text_color) = match self.variant {
            BadgeVariant::Default => (rgb(0x414868), rgb(0xc0caf5)),
            BadgeVariant::Primary => (rgb(0x7aa2f7), rgb(0x1a1b26)),
            BadgeVariant::Success => (rgb(0x9ece6a), rgb(0x1a1b26)),
            BadgeVariant::Warning => (rgb(0xe0af68), rgb(0x1a1b26)),
            BadgeVariant::Danger => (rgb(0xf7768e), rgb(0x1a1b26)),
        };

        div()
            .px(px6())
            .py(px2())
            .rounded_full()
            .bg(bg)
            .child(
                div()
                    .child(self.text.clone())
                    .text_size(px10())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text_color)
            )
    }
}

/// Tooltip
pub struct Tooltip {
    content: SharedString,
    child: Box<dyn Render>,
}

impl Tooltip {
    pub fn new(content: impl Into<SharedString>, child: impl Render + 'static) -> Self {
        Self {
            content: content.into(),
            child: Box::new(child),
        }
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .relative()
            .child(self.child.as_ref())
            .on_mouse_enter(move |_, _| {
                // Show tooltip
            })
            .on_mouse_leave(move |_, _| {
                // Hide tooltip
            })
    }
}

/// Modal
pub struct Modal {
    title: SharedString,
    open: bool,
    children: Vec<Box<dyn Render>>,
    on_close: Option<Box<dyn Fn(&mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl Modal {
    pub fn new(title: impl Into<SharedString>, open: bool) -> Self {
        Self {
            title: title.into(),
            open,
            children: Vec::new(),
            on_close: None,
        }
    }

    pub fn child(mut self, child: impl Render + 'static) -> Self {
        self.children.push(Box::new(child));
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut gpui::Window, &mut gpui::AppContext) + 'static) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

impl Render for Modal {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }

        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).alpha(0.6))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px500())
                    .max_h(px400())
                    .bg(rgb(0x1a1b26))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(0x292e42))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px20())
                            .py(px16())
                            .border_b_1()
                            .border_color(rgb(0x292e42))
                            .child(
                                h3(self.title.clone()).text_color(cx.theme().colors().fg_primary)
                            )
                            .child(
                                IconButton::new("x".into())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Small)
                            )
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px20())
                            .overflow_y_auto()
                            .children(self.children.drain(..))
                    )
            )
    }
}

/// Dropdown
pub struct Dropdown {
    label: SharedString,
    options: Vec<(SharedString, SharedString)>,
    selected: Option<SharedString>,
    on_change: Option<Box<dyn Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl Dropdown {
    pub fn new(label: impl Into<SharedString>, options: Vec<(impl Into<SharedString>, impl Into<SharedString>)>) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(|(v, l)| (v.into(), l.into())).collect(),
            selected: None,
            on_change: None,
        }
    }

    pub fn selected(mut self, value: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Render for Dropdown {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let selected_label = self
            .options
            .iter()
            .find(|(v, _)| Some(v.clone()) == self.selected)
            .map(|(_, l)| l.as_ref())
            .unwrap_or("Select...");

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px12())
                    .text_color(rgb(0x565f89))
                    .text_transform(gpui::TextTransform::Uppercase)
                    .tracking(px0.5())
                    .child(self.label.clone())
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px12())
                    .py(px8())
                    .bg(rgb(0x1a1b26))
                    .border_1()
                    .border_color(rgb(0x292e42))
                    .rounded_md()
                    .cursor_pointer()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .w_full()
                            .child(
                                div()
                                    .child(selected_label)
                                    .text_size(px13())
                                    .text_color(if self.selected.is_some() {
                                        rgb(0xc0caf5)
                                    } else {
                                        rgb(0x565f89)
                                    })
                            )
                            .child(
                                div()
                                    .child("▼".to_string())
                                    .text_size(px16())
                                    .text_color(rgb(0x565f89))
                            )
                    )
    }
}

/// Tabs
pub struct Tabs {
    tabs: Vec<(SharedString, SharedString)>,
    active: SharedString,
    on_change: Option<Box<dyn Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static>>,
}

impl Tabs {
    pub fn new(tabs: Vec<(impl Into<SharedString>, impl Into<SharedString>)>) -> Self {
        Self {
            tabs: tabs.into_iter().map(|(id, label)| (id.into(), label.into())).collect(),
            active: SharedString::default(),
            on_change: None,
        }
    }

    pub fn active(mut self, id: impl Into<SharedString>) -> Self {
        self.active = id.into();
        self
    }

    pub fn on_change(mut self, handler: impl Fn(SharedString, &mut gpui::Window, &mut gpui::AppContext) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Render for Tabs {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .border_b_1()
                    .border_color(rgb(0x292e42))
                    .children(self.tabs.iter().map(|(id, label)| {
                        let is_active = *id == self.active;
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .px(px16())
                            .py(px10())
                            .text_color(if is_active { rgb(0x7aa2f7) } else { rgb(0x565f89) })
                            .font_weight(if is_active { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                            .border_b_2()
                            .border_color(if is_active { rgb(0x7aa2f7) } else { gpui::transparent() })
                            .cursor_pointer()
                            .child(span(label.clone()))
                    }))
            )
            .child(
                div()
                    .flex_1()
                    .p(px20())
            )
    }
}

/// Card
pub struct Card {
    children: Vec<Box<dyn Render>>,
    variant: CardVariant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardVariant {
    Default,
    Elevated,
    Outlined,
}

impl Card {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            variant: CardVariant::Default,
        }
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn child(mut self, child: impl Render + 'static) -> Self {
        self.children.push(Box::new(child));
        self
    }
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let (bg, border) = match self.variant {
            CardVariant::Default => (rgb(0x1a1b26), gpui::transparent()),
            CardVariant::Elevated => (rgb(0x24283b), gpui::transparent()),
            CardVariant::Outlined => (rgb(0x1a1b26), rgb(0x292e42)),
        };

        div()
            .bg(bg)
            .border_1()
            .border_color(border)
            .rounded_lg()
            .shadow_lg()
            .p(px20())
            .children(std::mem::take(&mut self.children))
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// List
pub struct List {
    items: Vec<Box<dyn Render>>,
    separator: bool,
}

impl List {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            separator: true,
        }
    }

    pub fn separator(mut self, show: bool) -> Self {
        self.separator = show;
        self
    }

    pub fn item(mut self, item: impl Render + 'static) -> Self {
        self.items.push(Box::new(item));
        self
    }
}

impl Render for List {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(self.items.drain(..).enumerate().map(|(i, item)| {
                div()
                    .flex()
                    .items_center()
                    .px(px12())
                    .py(px10())
                    .when(self.separator && i > 0, |this| {
                        this.border_t_1().border_color(rgb(0x292e42))
                    })
                    .child(item)
            })
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

/// Avatar
pub struct Avatar {
    name: SharedString,
    size: gpui::Pixels,
    color: Option<Rgba>,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            size: px32(),
            color: None,
        }
    }

    pub fn size(mut self, size: gpui::Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

impl Render for Avatar {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let initial = self.name.chars().next().unwrap_or('?').to_uppercase().to_string();
        let bg_color = self.color.unwrap_or(rgb(0x7aa2f7));

        div()
            .w(self.size)
            .h(self.size)
            .rounded_full()
            .bg(bg_color.opacity(0.2))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .child(initial)
                    .text_size(self.size.0 * 0.5)
                    .font_weight(FontWeight::BOLD)
                    .text_color(bg_color)
            )
    }
}

/// Progress bar
pub struct Progress {
    value: f32,
    variant: ProgressVariant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressVariant {
    Default,
    Success,
    Warning,
    Danger,
}

impl Progress {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            variant: ProgressVariant::Default,
        }
    }

    pub fn variant(mut self, variant: ProgressVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Render for Progress {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        let color = match self.variant {
            ProgressVariant::Default => rgb(0x7aa2f7),
            ProgressVariant::Success => rgb(0x9ece6a),
            ProgressVariant::Warning => rgb(0xe0af68),
            ProgressVariant::Danger => rgb(0xf7768e),
        };

        div()
            .h(px6())
            .rounded_full()
            .bg(rgb(0x1a1b26))
            .child(
                div()
                    .h_full()
                    .w_pct(self.value * 100.0)
                    .rounded_full()
                    .bg(color)
                    .transition(gpui::Transition::all(std::time::Duration::from_millis(200)))
            )
    }
}

/// Skeleton loader
pub struct Skeleton {
    width: Option<gpui::Pixels>,
    height: gpui::Pixels,
}

impl Skeleton {
    pub fn new(height: gpui::Pixels) -> Self {
        Self {
            width: None,
            height,
        }
    }

    pub fn width(mut self, width: gpui::Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

impl Render for Skeleton {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .h(self.height)
            .w(self.width.unwrap_or(gpui::pct(100.0)))
            .rounded_md()
            .bg(rgb(0x292e42))
            .animate(|animation| {
                animation
                    .duration(std::time::Duration::from_millis(1500))
                    .repeat(gpui::AnimationRepeat::Infinite)
                    .keyframes(vec![
                        gpui::Keyframe { progress: 0.0, opacity: 0.4 },
                        gpui::Keyframe { progress: 0.5, opacity: 0.8 },
                        gpui::Keyframe { progress: 1.0, opacity: 0.4 },
                    ])
            })
    }
}
