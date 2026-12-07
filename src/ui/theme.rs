use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Dark => "Dunkel (Dark)",
            Self::Light => "Hell (Light)",
        }
    }

    pub fn toggle(&self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn theme(&self) -> Theme {
        match self {
            Self::Dark => Theme::dark(),
            Self::Light => Theme::light(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub mode: ThemeMode,
    pub primary: Color,
    pub accent: Color,
    pub text: Color,
    pub text_muted: Color,
    pub border: Color,
    pub border_focused: Color,
    pub success: Color,
    pub error: Color,
    pub warning: Color,
    pub tag: Color,
    pub priority_high: Color,
    pub priority_medium: Color,
    pub priority_low: Color,
    pub priority_none: Color,
    pub status_in_progress: Color,
    pub status_in_test: Color,
    pub status_planned: Color,
    pub status_default: Color,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            primary: Color::Cyan,
            accent: Color::Yellow,
            text: Color::White,
            text_muted: Color::DarkGray,
            border: Color::DarkGray,
            border_focused: Color::Yellow,
            success: Color::Green,
            error: Color::Red,
            warning: Color::Yellow,
            tag: Color::Magenta,
            priority_high: Color::Red,
            priority_medium: Color::Yellow,
            priority_low: Color::Blue,
            priority_none: Color::DarkGray,
            status_in_progress: Color::Cyan,
            status_in_test: Color::LightMagenta,
            status_planned: Color::Blue,
            status_default: Color::Yellow,
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            primary: Color::Rgb(20, 60, 150),      // Deep navy blue
            accent: Color::Rgb(180, 70, 0),        // Deep warm amber
            text: Color::Rgb(20, 20, 20),          // Sharp charcoal black
            text_muted: Color::Rgb(100, 100, 100), // High-contrast readable gray
            border: Color::Rgb(160, 160, 160),
            border_focused: Color::Rgb(20, 60, 150),
            success: Color::Rgb(0, 130, 45), // Deep forest green
            error: Color::Rgb(185, 20, 20),  // Crimson red
            warning: Color::Rgb(175, 80, 0), // Warm dark amber
            tag: Color::Rgb(125, 20, 135),   // Deep violet
            priority_high: Color::Rgb(185, 20, 20),
            priority_medium: Color::Rgb(175, 80, 0),
            priority_low: Color::Rgb(20, 60, 150),
            priority_none: Color::Rgb(110, 110, 110),
            status_in_progress: Color::Rgb(0, 105, 160),
            status_in_test: Color::Rgb(125, 20, 135),
            status_planned: Color::Rgb(20, 60, 150),
            status_default: Color::Rgb(175, 80, 0),
        }
    }

    pub fn status_color(&self, status_name: &str) -> Color {
        match status_name.to_lowercase().as_str() {
            "in umsetzung" | "in progress" => self.status_in_progress,
            "in test" | "in review" | "testing" => self.status_in_test,
            "in planung" | "planned" => self.status_planned,
            _ => self.status_default,
        }
    }
}
