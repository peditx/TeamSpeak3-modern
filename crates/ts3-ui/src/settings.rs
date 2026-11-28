//! Settings panel - Voice Studio, Notifications, Theming, etc.

use gpui::{
    div, px, px2, px4, px8, px12, px16, px24, rem, rgb, rgba,
    App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled,
    KeyDownEvent, keystroke,
};
use ts3_core::types::{
    AppSettings, VoiceSettings, VoiceMode, NotificationSettings,
    ThemeConfig, ThemeColors, Density, Codec,
};
use crate::components::*;

pub struct SettingsPanel {
    theme: crate::theme::Theme,
    settings: AppSettings,
    active_tab: SettingsTab,
    is_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Voice,
    Notifications,
    Appearance,
    General,
    Keybinds,
}

impl SettingsPanel {
    pub fn new(theme: crate::theme::Theme, settings: AppSettings) -> Self {
        Self {
            theme,
            settings,
            active_tab: SettingsTab::Voice,
            is_open: false,
        }
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }
}

impl Render for SettingsPanel {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::AppContext) -> impl IntoElement {
        if !self.is_open {
            return div().into_any_element();
        }

        let settings = self.settings.clone();
        let theme = settings.theme.colors;

        div()
            .id("settings-panel")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).alpha(0.6))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(gpui::MouseButton::Left, move |_, cx| {
                // Close on backdrop click
            })
            .child(
                div()
                    .id("settings-modal")
                    .w(px600())
                    .max_h(px500())
                    .bg(theme.bg_primary)
                    .rounded_lg()
                    .border_1()
                    .border_color(theme.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .child(
                        // Header
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px20())
                            .py(px16())
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                h2("Settings")
                                    .text_color(theme.fg_primary)
                            )
                            .child(
                                IconButton::new("x".into())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Small)
                                    .on_click(move |_, cx| {
                                        // Close panel
                                    })
                            )
                    )
                    .child(
                        // Content
                        div()
                            .flex_1()
                            .flex()
                            .overflow_hidden()
                            .child(
                                // Tabs sidebar
                                div()
                                    .w(px140())
                                    .bg(theme.bg_secondary)
                                    .border_r_1()
                                    .border_color(theme.border)
                                    .flex()
                                    .flex_col()
                                    .py(px12())
                                    .px(px8())
                                    .gap_1()
                                    .child(SettingsTabButton::new("Voice", SettingsTab::Voice, self.active_tab, theme))
                                    .child(SettingsTabButton::new("Notifications", SettingsTab::Notifications, self.active_tab, theme))
                                    .child(SettingsTabButton::new("Appearance", SettingsTab::Appearance, self.active_tab, theme))
                                    .child(SettingsTabButton::new("General", SettingsTab::General, self.active_tab, theme))
                                    .child(SettingsTabButton::new("Keybinds", SettingsTab::Keybinds, self.active_tab, theme))
                            )
                            .child(
                                // Tab content
                                div()
                                    .flex_1()
                                    .p(px20())
                                    .overflow_y_auto()
                                    .child(match self.active_tab {
                                        SettingsTab::Voice => VoiceSettingsPanel::new(settings.voice.clone(), theme),
                                        SettingsTab::Notifications => NotificationsPanel::new(settings.notifications.clone(), theme),
                                        SettingsTab::Appearance => AppearancePanel::new(settings.theme.clone(), theme),
                                        SettingsTab::General => GeneralPanel::new(settings.clone(), theme),
                                        SettingsTab::Keybinds => KeybindsPanel::new(theme),
                                    })
                            )
                    )
            )
    }
}

impl Focusable for SettingsPanel {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        FocusHandle::new()
    }
}

/// Settings tab button
struct SettingsTabButton {
    label: &'static str,
    tab: SettingsTab,
    active: SettingsTab,
    theme: ThemeColors,
}

impl SettingsTabButton {
    fn new(label: &'static str, tab: SettingsTab, active: SettingsTab, theme: ThemeColors) -> Self {
        Self { label, tab, active, theme }
    }
}

impl Render for SettingsTabButton {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let is_active = self.active == self.tab;

        div()
            .id(format!("settings-tab-{}", self.tab as u8))
            .flex()
            .items_center()
            .gap_2()
            .px(px12())
            .py(px8())
            .rounded_md()
            .bg(if is_active { self.theme.accent.opacity(0.2) } else { transparent })
            .text_color(if is_active { self.theme.accent } else { self.theme.fg_secondary })
            .cursor_pointer()
            .on_click(move |_, _| {
                // Tab click handled by parent
            })
            .child(
                span(self.label)
                    .text_size(px13())
                    .font_weight(if is_active { FontWeight::MEDIUM } else { FontWeight::NORMAL })
            )
    }
}

/// Voice settings panel (Voice Studio)
struct VoiceSettingsPanel {
    settings: VoiceSettings,
    theme: ThemeColors,
}

impl VoiceSettingsPanel {
    fn new(settings: VoiceSettings, theme: ThemeColors) -> Self {
        Self { settings, theme }
    }
}

impl Render for VoiceSettingsPanel {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                // Transmission mode
                SettingsSection::new("Transmission Mode", self.theme)
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .children([
                                VoiceModeOption::new("Voice Activation", VoiceMode::VoiceActivation, self.settings.mode, self.theme),
                                VoiceModeOption::new("Push to Talk", VoiceMode::PushToTalk, self.settings.mode, self.theme),
                                VoiceModeOption::new("Continuous", VoiceMode::Continuous, self.settings.mode, self.theme),
                            ])
                    )
            )
            .child(
                // Voice Activation settings
                SettingsSection::new("Voice Activation", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                SliderSetting::new(
                                    "Sensitivity",
                                    self.settings.vad_level as f32,
                                    0.0,
                                    100.0,
                                    self.theme,
                                )
                            )
                            .child(
                                CheckboxSetting::new(
                                    "Noise Suppression",
                                    self.settings.noise_suppression,
                                    self.theme,
                                )
                            )
                            .when(self.settings.noise_suppression, |this| {
                                this.child(
                                    SliderSetting::new(
                                        "Noise Suppression Level",
                                        self.settings.noise_suppression_level as f32,
                                        0.0,
                                        100.0,
                                        self.theme,
                                    )
                                )
                            })
                            .child(
                                CheckboxSetting::new(
                                    "Automatic Gain Control",
                                    self.settings.automatic_gain_control,
                                    self.theme,
                                )
                            )
                            .child(
                                CheckboxSetting::new(
                                    "Echo Cancellation",
                                    self.settings.echo_cancellation,
                                    self.theme,
                                )
                            )
                    )
            )
            .child(
                // Advanced Opus settings
                SettingsSection::new("Advanced (Opus)", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                SliderSetting::new(
                                    "Bitrate (kbps)",
                                    self.settings.opus_bitrate as f32 / 1000.0,
                                    6.0,
                                    510.0,
                                    self.theme,
                                )
                            )
                            .child(
                                SliderSetting::new(
                                    "Complexity",
                                    self.settings.opus_complexity as f32,
                                    0.0,
                                    10.0,
                                    self.theme,
                                )
                            )
                            .child(
                                CheckboxSetting::new(
                                    "Forward Error Correction (FEC)",
                                    self.settings.opus_fec,
                                    self.theme,
                                )
                            )
                            .child(
                                CheckboxSetting::new(
                                    "Discontinuous Transmission (DTX)",
                                    self.settings.opus_dtx,
                                    self.theme,
                                )
                            )
                            .child(
                                SliderSetting::new(
                                    "Expected Packet Loss %",
                                    self.settings.opus_packet_loss as f32,
                                    0.0,
                                    50.0,
                                    self.theme,
                                )
                            )
                    )
            )
            .child(
                // Volume
                SettingsSection::new("Volume", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                SliderSetting::new(
                                    "Microphone Volume",
                                    self.settings.volume_in,
                                    0.0,
                                    2.0,
                                    self.theme,
                                )
                            )
                            .child(
                                SliderSetting::new(
                                    "Speaker Volume",
                                    self.settings.volume_out,
                                    0.0,
                                    2.0,
                                    self.theme,
                                )
                            )
                    )
            )
    }
}

/// Voice mode option button
struct VoiceModeOption {
    label: &'static str,
    mode: VoiceMode,
    current: VoiceMode,
    theme: ThemeColors,
}

impl VoiceModeOption {
    fn new(label: &'static str, mode: VoiceMode, current: VoiceMode, theme: ThemeColors) -> Self {
        Self { label, mode, current, theme }
    }
}

impl Render for VoiceModeOption {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let is_active = self.current == self.mode;

        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .py(px10())
            .px(px16())
            .rounded_md()
            .bg(if is_active { self.theme.accent } else { self.theme.bg_tertiary })
            .text_color(if is_active { self.theme.bg_primary } else { self.theme.fg_primary })
            .border_1()
            .border_color(if is_active { self.theme.accent } else { self.theme.border })
            .cursor_pointer()
            .child(
                span(self.label)
                    .text_size(px12())
                    .font_weight(if is_active { FontWeight::MEDIUM } else { FontWeight::NORMAL })
            )
    }
}

/// Notifications panel
struct NotificationsPanel {
    settings: NotificationSettings,
    theme: ThemeColors,
}

impl NotificationsPanel {
    fn new(settings: NotificationSettings, theme: ThemeColors) -> Self {
        Self { settings, theme }
    }
}

impl Render for NotificationsPanel {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                SettingsSection::new("General", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(CheckboxSetting::new("Enable Notifications", self.settings.enabled, self.theme))
                            .child(CheckboxSetting::new("Play Sounds", self.settings.sound_enabled, self.theme))
                    )
            )
            .child(
                SettingsSection::new("Sound Pack", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                SelectSetting::new(
                                    "Sound Pack",
                                    &self.settings.sound_pack,
                                    &["TS3 Classic", "Tactical Radio", "Studio Chime", "Esports Beep", "Silent"],
                                    self.theme,
                                )
                            )
                    )
            )
            .child(
                SettingsSection::new("Events", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(CheckboxSetting::new("User Joined Channel", self.settings.notify_on_join, self.theme))
                            .child(CheckboxSetting::new("User Left Channel", self.settings.notify_on_leave, self.theme))
                            .child(CheckboxSetting::new("Chat Message", self.settings.notify_on_message, self.theme))
                            .child(CheckboxSetting::new("Poke Received", self.settings.notify_on_poke, self.theme))
                    )
            )
            .child(
                SettingsSection::new("Keywords", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(CheckboxSetting::new("Notify on Keywords", !self.settings.keywords.is_empty(), self.theme))
                            .child(
                                TextInputSetting::new(
                                    "Keywords (comma separated)",
                                    &self.settings.keywords.join(", "),
                                    self.theme,
                                )
                            )
                    )
            )
            .child(
                SettingsSection::new("Behavior", self.theme)
                    .child(
                        CheckboxSetting::new(
                            "Suppress While Focused",
                            self.settings.suppress_while_focused,
                            self.theme,
                        )
                    )
            )
    }
}

/// Appearance panel (Theming)
struct AppearancePanel {
    theme: ThemeConfig,
    theme_colors: ThemeColors,
}

impl AppearancePanel {
    fn new(theme: ThemeConfig, theme_colors: ThemeColors) -> Self {
        Self { theme, theme_colors }
    }
}

impl Render for AppearancePanel {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let builtin_themes = [
            "Tokyo Night", "Catppuccin Mocha", "Catppuccin Latte", "Hackerman",
            "Kanagawa", "Nord", "Dracula", "Gruvbox Dark",
            "Gruvbox Light", "Rose Pine", "Solarized Dark", "Solarized Light",
        ];

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                SettingsSection::new("Theme", self.theme_colors)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .children(builtin_themes.iter().map(|name| {
                                ThemePreview::new(*name, self.theme.name == *name, self.theme_colors)
                            }))
                    )
            )
            .child(
                SettingsSection::new("Density", self.theme_colors)
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .children([
                                DensityOption::new("Compact", Density::Compact, self.theme.density, self.theme_colors),
                                DensityOption::new("Comfortable", Density::Comfortable, self.theme.density, self.theme_colors),
                                DensityOption::new("Spacious", Density::Spacious, self.theme.density, self.theme_colors),
                            ])
                    )
            )
            .child(
                SettingsSection::new("Custom Colors", self.theme_colors)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(ColorPickerSetting::new("Background Primary", &self.theme.colors.bg_primary, self.theme_colors))
                            .child(ColorPickerSetting::new("Background Secondary", &self.theme.colors.bg_secondary, self.theme_colors))
                            .child(ColorPickerSetting::new("Accent", &self.theme.colors.accent, self.theme_colors))
                            .child(ColorPickerSetting::new("Speaking Indicator", &self.theme.colors.speaking, self.theme_colors))
                            .child(ColorPickerSetting::new("Muted Indicator", &self.theme.colors.muted, self.theme_colors))
                    )
            )
    }
}

/// Theme preview card
struct ThemePreview {
    name: &'static str,
    is_active: bool,
    theme: ThemeColors,
}

impl ThemePreview {
    fn new(name: &'static str, is_active: bool, theme: ThemeColors) -> Self {
        Self { name, is_active, theme }
    }
}

impl Render for ThemePreview {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let theme_colors = match self.name {
            "Tokyo Night" => ThemeColors::tokyo_night(),
            "Catppuccin Mocha" => ThemeColors::catppuccin_mocha(),
            "Hackerman" => ThemeColors::hackerman(),
            "Nord" => ThemeColors::nord(),
            "Dracula" => ThemeColors::dracula(),
            "Gruvbox Dark" => ThemeColors::gruvbox_dark(),
            "Gruvbox Light" => ThemeColors::gruvbox_light(),
            "Kanagawa" => ThemeColors::kanagawa(),
            "Rose Pine" => ThemeColors::rose_pine(),
            "Solarized Dark" => ThemeColors::solarized_dark(),
            "Solarized Light" => ThemeColors::solarized_light(),
            _ => self.theme,
        };

        div()
            .id(format!("theme-preview-{}", self.name.replace(' ', "-").to_lowercase()))
            .w(px80())
            .h(px60())
            .rounded_md()
            .border_2()
            .border_color(if self.is_active { self.theme.accent } else { theme_colors.border })
            .bg(theme_colors.bg_primary)
            .flex()
            .flex_col()
            .cursor_pointer()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .child(
                        div()
                            .w(px16())
                            .h(px16())
                            .rounded_full()
                            .bg(theme_colors.accent)
                    )
                    .child(
                        div()
                            .w(px12())
                            .h(px12())
                            .rounded_full()
                            .bg(theme_colors.speaking)
                    )
                    .child(
                        div()
                            .w(px12())
                            .h(px12())
                            .rounded_full()
                            .bg(theme_colors.muted)
                    )
            )
            .child(
                div()
                    .px(px4())
                    .py(px2())
                    .bg(theme_colors.bg_secondary)
                    .border_t_1()
                    .border_color(theme_colors.border)
                    .child(
                        span(self.name)
                            .text_size(px9())
                            .text_color(theme_colors.fg_secondary)
                            .truncate()
                    )
            )
    }
}

/// Density option button
struct DensityOption {
    label: &'static str,
    density: Density,
    current: Density,
    theme: ThemeColors,
}

impl DensityOption {
    fn new(label: &'static str, density: Density, current: Density, theme: ThemeColors) -> Self {
        Self { label, density, current, theme }
    }
}

impl Render for DensityOption {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let is_active = self.current == self.density;

        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .py(px10())
            .px(px16())
            .rounded_md()
            .bg(if is_active { self.theme.accent } else { self.theme.bg_tertiary })
            .text_color(if is_active { self.theme.bg_primary } else { self.theme.fg_primary })
            .border_1()
            .border_color(if is_active { self.theme.accent } else { self.theme.border })
            .cursor_pointer()
            .child(
                span(self.label)
                    .text_size(px12())
                    .font_weight(if is_active { FontWeight::MEDIUM } else { FontWeight::NORMAL })
            )
    }
}

/// General settings panel
struct GeneralPanel {
    settings: AppSettings,
    theme: ThemeColors,
}

impl GeneralPanel {
    fn new(settings: AppSettings, theme: ThemeColors) -> Self {
        Self { settings, theme }
    }
}

impl Render for GeneralPanel {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                SettingsSection::new("Language", self.theme)
                    .child(
                        SelectSetting::new(
                            "Language",
                            &self.settings.language,
                            &["en", "de", "fr", "es", "ru", "zh", "ja", "ko", "pt", "tr", "pl"],
                            self.theme,
                        )
                    )
            )
            .child(
                SettingsSection::new("Startup", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(CheckboxSetting::new("Minimize to Tray", self.settings.minimize_to_tray, self.theme))
                            .child(CheckboxSetting::new("Start Minimized", self.settings.start_minimized, self.theme))
                    )
            )
            .child(
                SettingsSection::new("Auto Connect", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                TextInputSetting::new(
                                    "Server IDs (one per line)",
                                    &self.settings.auto_connect.iter().map(|id| id.to_string()).collect::<Vec<_>>().join("\n"),
                                    self.theme,
                                )
                            )
                    )
            )
    }
}

/// Keybinds panel
struct KeybindsPanel {
    theme: ThemeColors,
}

impl KeybindsPanel {
    fn new(theme: ThemeColors) -> Self {
        Self { theme }
    }
}

impl Render for KeybindsPanel {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let keybinds = [
            ("Connect", "Cmd+N"),
            ("Disconnect", "Cmd+Shift+D"),
            ("Toggle Mute", "M"),
            ("Toggle Deafen", "D"),
            ("Push to Talk", "Space"),
            ("Settings", "Cmd+,"),
            ("Next Server", "Cmd+]"),
            ("Previous Server", "Cmd+["),
            ("Next Channel", "Ctrl+Tab"),
            ("Previous Channel", "Ctrl+Shift+Tab"),
        ];

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                SettingsSection::new("Keyboard Shortcuts", self.theme)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .children(keybinds.iter().map(|(action, key)| {
                                KeybindRow::new(action, key, self.theme)
                            }))
                    )
            )
    }
}

/// Keybind row
struct KeybindRow {
    action: &'static str,
    key: &'static str,
    theme: ThemeColors,
}

impl KeybindRow {
    fn new(action: &'static str, key: &'static str, theme: ThemeColors) -> Self {
        Self { action, key, theme }
    }
}

impl Render for KeybindRow {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .py(px8())
            .px(px12())
            .rounded_md()
            .bg(self.theme.bg_secondary)
            .child(
                span(self.action)
                    .text_size(px13())
                    .text_color(self.theme.fg_primary)
            )
            .child(
                span(self.key)
                    .text_size(px12())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.theme.fg_muted)
                    .bg(self.theme.bg_tertiary)
                    .px(px8())
                    .py(px4())
                    .rounded_md()
            )
    }
}

/// Settings section container
struct SettingsSection {
    title: &'static str,
    theme: ThemeColors,
    children: Vec<Box<dyn gpui::IntoElement>>,
}

impl SettingsSection {
    fn new(title: &'static str, theme: ThemeColors) -> Self {
        Self { title, theme, children: Vec::new() }
    }

    fn child(mut self, child: impl gpui::IntoElement + 'static) -> Self {
        self.children.push(Box::new(child));
        self
    }
}

impl Render for SettingsSection {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                span(self.title)
                    .text_size(px12())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.theme.fg_muted)
                    .text_transform(gpui::TextTransform::Uppercase)
                    .tracking(px0.5())
            )
            .children(std::mem::take(&mut self.children))
    }
}

/// Checkbox setting
struct CheckboxSetting {
    label: &'static str,
    value: bool,
    theme: ThemeColors,
}

impl CheckboxSetting {
    fn new(label: &'static str, value: bool, theme: ThemeColors) -> Self {
        Self { label, value, theme }
    }
}

impl Render for CheckboxSetting {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px20())
                    .h(px20())
                    .rounded_md()
                    .border_1()
                    .border_color(if self.value { self.theme.accent } else { self.theme.border })
                    .bg(if self.value { self.theme.accent } else { transparent })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(self.value, |this| {
                        this.child(
                            Icon::new("check")
                                .size(px12())
                                .text_color(self.theme.bg_primary)
                        )
                    })
            )
            .child(
                span(self.label)
                    .text_size(px13())
                    .text_color(self.theme.fg_primary)
            )
    }
}

/// Slider setting
struct SliderSetting {
    label: &'static str,
    value: f32,
    min: f32,
    max: f32,
    theme: ThemeColors,
}

impl SliderSetting {
    fn new(label: &'static str, value: f32, min: f32, max: f32, theme: ThemeColors) -> Self {
        Self { label, value, min, max, theme }
    }
}

impl Render for SliderSetting {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        let progress = (self.value - self.min) / (self.max - self.min);

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        span(self.label)
                            .text_size(px13())
                            .text_color(self.theme.fg_primary)
                    )
                    .child(
                        span(format!("{:.0}", self.value))
                            .text_size(px12())
                            .text_color(self.theme.fg_muted)
                            .font_weight(FontWeight::MEDIUM)
                    )
            )
            .child(
                div()
                    .h(px6())
                    .rounded_full()
                    .bg(self.theme.bg_tertiary)
                    .child(
                        div()
                            .h_full()
                            .w_pct(self.value * 100.0)
                            .rounded_full()
                            .bg(self.theme.accent)
                            .transition(gpui::Transition::all(std::time::Duration::from_millis(200)))
                    )
            )
    }
}

/// Select setting
struct SelectSetting {
    label: &'static str,
    value: &'static str,
    options: &'static [&'static str],
    theme: ThemeColors,
}

impl SelectSetting {
    fn new(label: &'static str, value: &'static str, options: &'static [&'static str], theme: ThemeColors) -> Self {
        Self { label, value, options, theme }
    }
}

impl Render for SelectSetting {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                span(self.label)
                    .text_size(px13())
                    .text_color(self.theme.fg_primary)
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px12())
                    .py(px8())
                    .bg(self.theme.bg_secondary)
                    .border_1()
                    .border_color(self.theme.border)
                    .rounded_md()
                    .cursor_pointer()
                    .child(
                        span(self.value)
                            .text_size(px13())
                            .text_color(self.theme.fg_primary)
                            .flex_1()
                    )
                    .child(
                        Icon::new("chevron-down")
                            .size(px16())
                            .text_color(self.theme.fg_muted)
                    )
            )
    }
}

/// Text input setting
struct TextInputSetting {
    label: &'static str,
    value: &'static str,
    theme: ThemeColors,
}

impl TextInputSetting {
    fn new(label: &'static str, value: &'static str, theme: ThemeColors) -> Self {
        Self { label, value, theme }
    }
}

impl Render for TextInputSetting {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                span(self.label)
                    .text_size(px13())
                    .text_color(self.theme.fg_primary)
            )
            .child(
                div()
                    .px(px12())
                    .py(px8())
                    .bg(self.theme.bg_secondary)
                    .border_1()
                    .border_color(self.theme.border)
                    .rounded_md()
                    .child(
                        span(self.value)
                            .text_size(px13())
                            .text_color(self.theme.fg_primary)
                    )
            )
    }
}

/// Color picker setting
struct ColorPickerSetting {
    label: &'static str,
    value: &'static str,
    theme: ThemeColors,
}

impl ColorPickerSetting {
    fn new(label: &'static str, value: &'static str, theme: ThemeColors) -> Self {
        Self { label, value, theme }
    }
}

impl Render for ColorPickerSetting {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::AppContext) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                span(self.label)
                    .text_size(px13())
                    .text_color(self.theme.fg_primary)
                    .w(px160())
            )
            .child(
                div()
                    .w(px40())
                    .h(px24())
                    .rounded_md()
                    .border_1()
                    .border_color(self.theme.border)
                    .bg(self.value.parse::<gpui::Rgba>().unwrap_or(gpui::transparent))
            )
            .child(
                div()
                    .px(px12())
                    .py(px6())
                    .bg(self.theme.bg_secondary)
                    .border_1()
                    .border_color(self.theme.border)
                    .rounded_md()
                    .child(
                        span(self.value)
                            .text_size(px12())
                            .text_color(self.theme.fg_muted)
                    )
            )
    }
}
