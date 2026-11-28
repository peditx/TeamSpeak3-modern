//! Theme system for TeamSpeak 3 UI with egui

use epaint::{Color32, FontFamily, FontWeight, FontId, Rounding, Stroke, Style, TextStyle, Visuals};
use std::collections::HashMap;
use ts3_core::types::ThemeConfig;

/// Predefined themes matching TS3 peditx themes
pub const THEMES: &[(&str, ThemeColors)] = &[
    ("Tokyo Night", ThemeColors::tokyo_night()),
    ("Catppuccin Mocha", ThemeColors::catppuccin_mocha()),
    ("Catppuccin Latte", ThemeColors::catppuccin_latte()),
    ("Hackerman", ThemeColors::hackerman()),
    ("Nord", ThemeColors::nord()),
    ("Dracula", ThemeColors::dracula()),
    ("Gruvbox Dark", ThemeColors::gruvbox_dark()),
    ("Gruvbox Light", ThemeColors::gruvbox_light()),
    ("Kanagawa", ThemeColors::kanagawa()),
    ("Rose Pine", ThemeColors::rose_pine()),
    ("Solarized Dark", ThemeColors::solarized_dark()),
    ("Solarized Light", ThemeColors::solarized_light()),
);

#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub bg_primary: Color32,
    pub bg_secondary: Color32,
    pub bg_tertiary: Color32,
    pub fg_primary: Color32,
    pub fg_secondary: Color32,
    pub fg_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub border: Color32,
    pub speaking: Color32,
    pub muted: Color32,
    pub deafened: Color32,
    pub priority_speaker: Color32,
    pub online: Color32,
    pub away: Color32,
    pub busy: Color32,
    pub offline: Color32,
}

impl ThemeColors {
    fn color(hex: &str) -> Color32 {
        Color32::from_hex(hex).unwrap_or(Color32::GRAY)
    }

    pub fn tokyo_night() -> Self {
        Self {
            bg_primary: Self::color("#1a1b26"),
            bg_secondary: Self::color("#24283b"),
            bg_tertiary: Self::color("#414868"),
            fg_primary: Self::color("#c0caf5"),
            fg_secondary: Self::color("#a9b1d6"),
            fg_muted: Self::color("#565f89"),
            accent: Self::color("#7aa2f7"),
            accent_hover: Self::color("#89b4fa"),
            border: Self::color("#292e42"),
            speaking: Self::color("#9ece6a"),
            muted: Self::color("#f7768e"),
            deafened: Self::color("#ff9e64"),
            priority_speaker: Self::color("#e0af68"),
            online: Self::color("#9ece6a"),
            away: Self::color("#e0af68"),
            busy: Self::color("#f7768e"),
            offline: Self::color("#565f89"),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            bg_primary: Self::color("#1e1e2e"),
            bg_secondary: Self::color("#181825"),
            bg_tertiary: Self::color("#313244"),
            fg_primary: Self::color("#cdd6f4"),
            fg_secondary: Self::color("#bac2de"),
            fg_muted: Self::color("#6c7086"),
            accent: Self::color("#89b4fa"),
            accent_hover: Self::color("#b4befe"),
            border: Self::color("#313244"),
            speaking: Self::color("#a6e3a1"),
            muted: Self::color("#f38ba8"),
            deafened: Self::color("#fab387"),
            priority_speaker: Self::color("#f9e2af"),
            online: Self::color("#a6e3a1"),
            away: Self::color("#f9e2af"),
            busy: Self::color("#f38ba8"),
            offline: Self::color("#6c7086"),
        }
    }

    pub fn catppuccin_latte() -> Self {
        Self {
            bg_primary: Self::color("#eff1f5"),
            bg_secondary: Self::color("#e6e9ef"),
            bg_tertiary: Self::color("#ccd0da"),
            fg_primary: Self::color("#4c4f69"),
            fg_secondary: Self::color("#5c5f77"),
            fg_muted: Self::color("#727488"),
            accent: Self::color("#1e66f5"),
            accent_hover: Self::color("#1a5edb"),
            border: Self::color("#ccd0da"),
            speaking: Self::color("#40a02b"),
            muted: Self::color("#d20f39"),
            deafened: Self::color("#fe640b"),
            priority_speaker: Self::color("#df8e1d"),
            online: Self::color("#40a02b"),
            away: Self::color("#df8e1d"),
            busy: Self::color("#d20f39"),
            offline: Self::color("#727488"),
        }
    }

    pub fn hackerman() -> Self {
        Self {
            bg_primary: Self::color("#000000"),
            bg_secondary: Self::color("#0a0a0a"),
            bg_tertiary: Self::color("#1a1a1a"),
            fg_primary: Self::color("#00ff00"),
            fg_secondary: Self::color("#00cc00"),
            fg_muted: Self::color("#008800"),
            accent: Self::color("#00ff00"),
            accent_hover: Self::color("#44ff44"),
            border: Self::color("#004400"),
            speaking: Self::color("#00ff00"),
            muted: Self::color("#ff0000"),
            deafened: Self::color("#ffaa00"),
            priority_speaker: Self::color("#ffff00"),
            online: Self::color("#00ff00"),
            away: Self::color("#ffff00"),
            busy: Self::color("#ff0000"),
            offline: Self::color("#008800"),
        }
    }

    pub fn nord() -> Self {
        Self {
            bg_primary: Self::color("#2e3440"),
            bg_secondary: Self::color("#3b4252"),
            bg_tertiary: Self::color("#434c5e"),
            fg_primary: Self::color("#eceff4"),
            fg_secondary: Self::color("#d8dee9"),
            fg_muted: Self::color("#4c566a"),
            accent: Self::color("#88c0d0"),
            accent_hover: Self::color("#8fbcbb"),
            border: Self::color("#3b4252"),
            speaking: Self::color("#a3be8c"),
            muted: Self::color("#bf616a"),
            deafened: Self::color("#ebcb8b"),
            priority_speaker: Self::color("#d08770"),
            online: Self::color("#a3be8c"),
            away: Self::color("#ebcb8b"),
            busy: Self::color("#bf616a"),
            offline: Self::color("#4c566a"),
        }
    }

    pub fn dracula() -> Self {
        Self {
            bg_primary: Self::color("#282a36"),
            bg_secondary: Self::color("#44475a"),
            bg_tertiary: Self::color("#6272a4"),
            fg_primary: Self::color("#f8f8f2"),
            fg_secondary: Self::color("#e9e9e4"),
            fg_muted: Self::color("#6272a4"),
            accent: Self::color("#bd93f9"),
            accent_hover: Self::color("#caa9fa"),
            border: Self::color("#44475a"),
            speaking: Self::color("#50fa7b"),
            muted: Self::color("#ff5555"),
            deafened: Self::color("#ffb86c"),
            priority_speaker: Self::color("#f1fa8c"),
            online: Self::color("#50fa7b"),
            away: Self::color("#f1fa8c"),
            busy: Self::color("#ff5555"),
            offline: Self::color("#6272a4"),
        }
    }

    pub fn gruvbox_dark() -> Self {
        Self {
            bg_primary: Self::color("#282828"),
            bg_secondary: Self::color("#3c3836"),
            bg_tertiary: Self::color("#504945"),
            fg_primary: Self::color("#ebdbb2"),
            fg_secondary: Self::color("#d5c4a1"),
            fg_muted: Self::color("#928374"),
            accent: Self::color("#fabd2f"),
            accent_hover: Self::color("#fe8019"),
            border: Self::color("#3c3836"),
            speaking: Self::color("#b8bb26"),
            muted: Self::color("#fb4934"),
            deafened: Self::color("#fe8019"),
            priority_speaker: Self::color("#d3869b"),
            online: Self::color("#b8bb26"),
            away: Self::color("#d3869b"),
            busy: Self::color("#fb4934"),
            offline: Self::color("#928374"),
        }
    }

    pub fn gruvbox_light() -> Self {
        Self {
            bg_primary: Self::color("#fbf1c7"),
            bg_secondary: Self::color("#ebdbb2"),
            bg_tertiary: Self::color("#d5c4a1"),
            fg_primary: Self::color("#282828"),
            fg_secondary: Self::color("#d5c4a1"),
            fg_muted: Self::color("#7c6f64"),
            accent: Self::color("#b57614"),
            accent_hover: Self::color("#af3a03"),
            border: Self::color("#d5c4a1"),
            speaking: Self::color("#98971a"),
            muted: Self::color("#cc241d"),
            deafened: Self::color("#af3a03"),
            priority_speaker: Self::color("#8f3f71"),
            online: Self::color("#98971a"),
            away: Self::color("#8f3f71"),
            busy: Self::color("#cc241d"),
            offline: Self::color("#7c6f64"),
        }
    }

    pub fn kanagawa() -> Self {
        Self {
            bg_primary: Self::color("#1f1f28"),
            bg_secondary: Self::color("#1f1f28"),
            bg_tertiary: Self::color("#363646"),
            fg_primary: Self::color("#dcd7ba"),
            fg_secondary: Self::color("#c8c093"),
            fg_muted: Self::color("#727169"),
            accent: Self::color("#7e9cd8"),
            accent_hover: Self::color("#9fb4d8"),
            border: Self::color("#363646"),
            speaking: Self::color("#76946a"),
            muted: Self::color("#c34043"),
            deafened: Self::color("#ffa066"),
            priority_speaker: Self::color("#dca561"),
            online: Self::color("#76946a"),
            away: Self::color("#dca561"),
            busy: Self::color("#c34043"),
            offline: Self::color("#727169"),
        }
    }

    pub fn rose_pine() -> Self {
        Self {
            bg_primary: Self::color("#191724"),
            bg_secondary: Self::color("#1f1d2e"),
            bg_tertiary: Self::color("#26233a"),
            fg_primary: Self::color("#e0def4"),
            fg_secondary: Self::color("#908caa"),
            fg_muted: Self::color("#6e6a86"),
            accent: Self::color("#ebbcba"),
            accent_hover: Self::color("#f6c177"),
            border: Self::color("#26233a"),
            speaking: Self::color("#31748f"),
            muted: Self::color("#eb6f92"),
            deafened: Self::color("#f6c177"),
            priority_speaker: Self::color("#9ccfd8"),
            online: Self::color("#31748f"),
            away: Self::color("#f6c177"),
            busy: Self::color("#eb6f92"),
            offline: Self::color("#6e6a86"),
        }
    }

    pub fn solarized_dark() -> Self {
        Self {
            bg_primary: Self::color("#002b36"),
            bg_secondary: Self::color("#073642"),
            bg_tertiary: Self::color("#586e75"),
            fg_primary: Self::color("#fdf6e3"),
            fg_secondary: Self::color("#eee8d5"),
            fg_muted: Self::color("#586e75"),
            accent: Self::color("#268bd2"),
            accent_hover: Self::color("#2aa198"),
            border: Self::color("#073642"),
            speaking: Self::color("#859900"),
            muted: Self::color("#dc322f"),
            deafened: Self::color("#b58900"),
            priority_speaker: Self::color("#d33682"),
            online: Self::color("#859900"),
            away: Self::color("#b58900"),
            busy: Self::color("#dc322f"),
            offline: Self::color("#586e75"),
        }
    }

    pub fn solarized_light() -> Self {
        Self {
            bg_primary: Self::color("#fdf6e3"),
            bg_secondary: Self::color("#eee8d5"),
            bg_tertiary: Self::color("#93a1a1"),
            fg_primary: Self::color("#002b36"),
            fg_secondary: Self::color("#073642"),
            fg_muted: Self::color("#586e75"),
            accent: Self::color("#268bd2"),
            accent_hover: Self::color("#2aa198"),
            border: Self::color("#eee8d5"),
            speaking: Self::color("#859900"),
            muted: Self::color("#dc322f"),
            deafened: Self::color("#b58900"),
            priority_speaker: Self::color("#d33682"),
            online: Self::color("#859900"),
            away: Self::color("#b58900"),
            busy: Self::color("#dc322f"),
            offline: Self::color("#586e75"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Theme wrapper for egui
pub struct Theme {
    pub colors: ThemeColors,
    pub density: Density,
}

impl Theme {
    pub fn new(colors: ThemeColors, density: Density) -> Self {
        Self { colors, density }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();

        // Colors
        style.visuals = Visuals {
            window_fill: self.colors.bg_primary,
            panel_fill: self.colors.bg_secondary,
            window_stroke: Stroke::new(1.0, self.colors.border),
            ..style.visuals
        };

        // Override specific colors
        style.visuals.widgets.noninteractive.bg_fill = self.colors.bg_secondary;
        style.visuals.widgets.inactive.bg_fill = self.colors.bg_tertiary;
        style.visuals.widgets.hovered.bg_fill = self.colors.accent;
        style.visuals.widgets.active.bg_fill = self.colors.accent_hover;

        // Text colors
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, self.colors.fg_primary);
        style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, self.colors.bg_primary);
        style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, self.colors.bg_primary);

        // Selection
        style.visuals.selection.bg_fill = self.colors.accent;
        style.visuals.selection.stroke = Stroke::new(1.0, self.colors.accent_hover);

        // Hyperlink
        style.visuals.hyperlink_color = self.colors.accent;

        // Text styles
        style.text_styles = [
            (TextStyle::Heading, FontId::new(28.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        ].into();

        // Spacing
        let spacing = match self.density {
            Density::Compact => 4.0,
            Density::Comfortable => 8.0,
            Density::Spacious => 12.0,
        };
        style.spacing.item_spacing = egui::vec2(spacing, spacing);
        style.spacing.button_padding = egui::vec2(spacing * 2.0, spacing);
        style.spacing.indent = spacing * 4.0;

        ctx.set_style(style);
    }
}

impl Theme {
    pub fn new(colors: ThemeColors, density: Density) -> Self {
        Self { colors, density }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            colors: ThemeColors::tokyo_night(),
            density: Density::Comfortable,
        }
    }
}
