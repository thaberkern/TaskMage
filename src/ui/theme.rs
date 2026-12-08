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
            Self::Dark => DarkTheme::default().to_theme(),
            Self::Light => LightTheme::default().to_theme(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DarkTheme {
    #[default]
    Dracula,
    CatppuccinMocha,
    Nord,
    TokyoNight,
    GruvboxDark,
}

impl DarkTheme {
    pub const ALL: [DarkTheme; 5] = [
        DarkTheme::Dracula,
        DarkTheme::CatppuccinMocha,
        DarkTheme::Nord,
        DarkTheme::TokyoNight,
        DarkTheme::GruvboxDark,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Dracula => "Dracula",
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::Nord => "Nord",
            Self::TokyoNight => "Tokyo Night",
            Self::GruvboxDark => "Gruvbox Dark",
        }
    }

    pub fn to_theme(&self) -> Theme {
        match self {
            Self::Dracula => Theme::dracula(),
            Self::CatppuccinMocha => Theme::catppuccin_mocha(),
            Self::Nord => Theme::nord_dark(),
            Self::TokyoNight => Theme::tokyo_night(),
            Self::GruvboxDark => Theme::gruvbox_dark(),
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Dracula => Self::CatppuccinMocha,
            Self::CatppuccinMocha => Self::Nord,
            Self::Nord => Self::TokyoNight,
            Self::TokyoNight => Self::GruvboxDark,
            Self::GruvboxDark => Self::Dracula,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Self::Dracula => Self::GruvboxDark,
            Self::CatppuccinMocha => Self::Dracula,
            Self::Nord => Self::CatppuccinMocha,
            Self::TokyoNight => Self::Nord,
            Self::GruvboxDark => Self::TokyoNight,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LightTheme {
    #[default]
    SolarizedLight,
    CatppuccinLatte,
    NordLight,
    TokyoNightDay,
    GruvboxLight,
}

impl LightTheme {
    pub const ALL: [LightTheme; 5] = [
        LightTheme::SolarizedLight,
        LightTheme::CatppuccinLatte,
        LightTheme::NordLight,
        LightTheme::TokyoNightDay,
        LightTheme::GruvboxLight,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::SolarizedLight => "Solarized Light",
            Self::CatppuccinLatte => "Catppuccin Latte",
            Self::NordLight => "Nord Light",
            Self::TokyoNightDay => "Tokyo Night Day",
            Self::GruvboxLight => "Gruvbox Light",
        }
    }

    pub fn to_theme(&self) -> Theme {
        match self {
            Self::SolarizedLight => Theme::solarized_light(),
            Self::CatppuccinLatte => Theme::catppuccin_latte(),
            Self::NordLight => Theme::nord_light(),
            Self::TokyoNightDay => Theme::tokyo_night_day(),
            Self::GruvboxLight => Theme::gruvbox_light(),
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::SolarizedLight => Self::CatppuccinLatte,
            Self::CatppuccinLatte => Self::NordLight,
            Self::NordLight => Self::TokyoNightDay,
            Self::TokyoNightDay => Self::GruvboxLight,
            Self::GruvboxLight => Self::SolarizedLight,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Self::SolarizedLight => Self::GruvboxLight,
            Self::CatppuccinLatte => Self::SolarizedLight,
            Self::NordLight => Self::CatppuccinLatte,
            Self::TokyoNightDay => Self::NordLight,
            Self::GruvboxLight => Self::TokyoNightDay,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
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
        Self::dracula()
    }

    pub fn light() -> Self {
        Self::solarized_light()
    }

    // 1. Dracula (Dark)
    pub fn dracula() -> Self {
        Self {
            name: "Dracula",
            mode: ThemeMode::Dark,
            primary: Color::Rgb(189, 147, 249),   // Dracula Purple
            accent: Color::Rgb(255, 121, 198),    // Dracula Pink
            text: Color::Rgb(248, 248, 242),      // Dracula Foreground
            text_muted: Color::Rgb(98, 114, 164), // Dracula Comment
            border: Color::Rgb(68, 71, 90),       // Current Line
            border_focused: Color::Rgb(189, 147, 249),
            success: Color::Rgb(80, 250, 123),  // Dracula Green
            error: Color::Rgb(255, 85, 85),     // Dracula Red
            warning: Color::Rgb(255, 184, 108), // Dracula Orange
            tag: Color::Rgb(139, 233, 253),     // Dracula Cyan
            priority_high: Color::Rgb(255, 85, 85),
            priority_medium: Color::Rgb(255, 184, 108),
            priority_low: Color::Rgb(139, 233, 253),
            priority_none: Color::Rgb(98, 114, 164),
            status_in_progress: Color::Rgb(139, 233, 253),
            status_in_test: Color::Rgb(189, 147, 249),
            status_planned: Color::Rgb(98, 114, 164),
            status_default: Color::Rgb(255, 184, 108),
        }
    }

    // 2. Catppuccin Mocha (Dark)
    pub fn catppuccin_mocha() -> Self {
        Self {
            name: "Catppuccin Mocha",
            mode: ThemeMode::Dark,
            primary: Color::Rgb(203, 166, 247),        // Mauve
            accent: Color::Rgb(250, 179, 135),         // Peach
            text: Color::Rgb(205, 214, 244),           // Text
            text_muted: Color::Rgb(108, 112, 134),     // Overlay0
            border: Color::Rgb(69, 71, 90),            // Surface1
            border_focused: Color::Rgb(137, 180, 250), // Blue
            success: Color::Rgb(166, 227, 161),        // Green
            error: Color::Rgb(243, 139, 168),          // Red
            warning: Color::Rgb(249, 226, 175),        // Yellow
            tag: Color::Rgb(245, 194, 231),            // Pink
            priority_high: Color::Rgb(243, 139, 168),
            priority_medium: Color::Rgb(250, 179, 135),
            priority_low: Color::Rgb(137, 220, 235), // Sky
            priority_none: Color::Rgb(108, 112, 134),
            status_in_progress: Color::Rgb(116, 199, 236), // Sapphire
            status_in_test: Color::Rgb(203, 166, 247),     // Mauve
            status_planned: Color::Rgb(137, 180, 250),     // Blue
            status_default: Color::Rgb(250, 179, 135),     // Peach
        }
    }

    // 3. Nord Dark (Dark)
    pub fn nord_dark() -> Self {
        Self {
            name: "Nord",
            mode: ThemeMode::Dark,
            primary: Color::Rgb(136, 192, 208), // Frost Cyan (Nord8)
            accent: Color::Rgb(129, 161, 193),  // Frost Blue (Nord9)
            text: Color::Rgb(236, 239, 244),    // Snow Storm (Nord6)
            text_muted: Color::Rgb(76, 86, 106), // Polar Night (Nord3)
            border: Color::Rgb(59, 66, 82),     // Polar Night (Nord1)
            border_focused: Color::Rgb(136, 192, 208),
            success: Color::Rgb(163, 190, 140), // Aurora Green (Nord14)
            error: Color::Rgb(191, 97, 106),    // Aurora Red (Nord11)
            warning: Color::Rgb(235, 203, 139), // Aurora Yellow (Nord13)
            tag: Color::Rgb(180, 142, 173),     // Aurora Purple (Nord15)
            priority_high: Color::Rgb(191, 97, 106),
            priority_medium: Color::Rgb(235, 203, 139),
            priority_low: Color::Rgb(129, 161, 193),
            priority_none: Color::Rgb(76, 86, 106),
            status_in_progress: Color::Rgb(136, 192, 208),
            status_in_test: Color::Rgb(180, 142, 173),
            status_planned: Color::Rgb(94, 129, 172), // Nord10
            status_default: Color::Rgb(208, 135, 112), // Aurora Orange (Nord12)
        }
    }

    // 4. Tokyo Night (Dark)
    pub fn tokyo_night() -> Self {
        Self {
            name: "Tokyo Night",
            mode: ThemeMode::Dark,
            primary: Color::Rgb(122, 162, 247),  // Tokyo Blue
            accent: Color::Rgb(255, 158, 100),   // Orange
            text: Color::Rgb(192, 202, 245),     // Foreground
            text_muted: Color::Rgb(86, 95, 137), // Comment
            border: Color::Rgb(41, 46, 66),      // Terminal Black
            border_focused: Color::Rgb(122, 162, 247),
            success: Color::Rgb(158, 206, 106), // Green
            error: Color::Rgb(247, 118, 142),   // Red
            warning: Color::Rgb(224, 175, 104), // Yellow
            tag: Color::Rgb(187, 154, 247),     // Purple
            priority_high: Color::Rgb(247, 118, 142),
            priority_medium: Color::Rgb(255, 158, 100),
            priority_low: Color::Rgb(125, 207, 255), // Cyan
            priority_none: Color::Rgb(86, 95, 137),
            status_in_progress: Color::Rgb(125, 207, 255),
            status_in_test: Color::Rgb(187, 154, 247),
            status_planned: Color::Rgb(122, 162, 247),
            status_default: Color::Rgb(224, 175, 104),
        }
    }

    // 5. Gruvbox Dark (Dark)
    pub fn gruvbox_dark() -> Self {
        Self {
            name: "Gruvbox Dark",
            mode: ThemeMode::Dark,
            primary: Color::Rgb(254, 128, 25),     // Bright Orange
            accent: Color::Rgb(250, 189, 47),      // Bright Yellow
            text: Color::Rgb(235, 219, 178),       // Light0
            text_muted: Color::Rgb(146, 131, 116), // Gray
            border: Color::Rgb(60, 56, 54),        // Dark1
            border_focused: Color::Rgb(254, 128, 25),
            success: Color::Rgb(184, 187, 38), // Bright Green
            error: Color::Rgb(251, 73, 52),    // Bright Red
            warning: Color::Rgb(250, 189, 47), // Bright Yellow
            tag: Color::Rgb(211, 134, 155),    // Bright Purple
            priority_high: Color::Rgb(251, 73, 52),
            priority_medium: Color::Rgb(250, 189, 47),
            priority_low: Color::Rgb(131, 165, 152), // Bright Blue
            priority_none: Color::Rgb(146, 131, 116),
            status_in_progress: Color::Rgb(142, 192, 124), // Bright Aqua
            status_in_test: Color::Rgb(211, 134, 155),
            status_planned: Color::Rgb(131, 165, 152),
            status_default: Color::Rgb(250, 189, 47),
        }
    }

    // 6. Solarized Light (Light)
    pub fn solarized_light() -> Self {
        Self {
            name: "Solarized Light",
            mode: ThemeMode::Light,
            primary: Color::Rgb(38, 139, 210),     // Blue
            accent: Color::Rgb(181, 137, 0),       // Yellow / Amber
            text: Color::Rgb(7, 54, 66),           // Base02
            text_muted: Color::Rgb(101, 123, 131), // Base00
            border: Color::Rgb(147, 161, 161),     // Base1
            border_focused: Color::Rgb(38, 139, 210),
            success: Color::Rgb(133, 153, 0), // Green
            error: Color::Rgb(220, 50, 47),   // Red
            warning: Color::Rgb(203, 75, 22), // Orange
            tag: Color::Rgb(108, 113, 196),   // Violet
            priority_high: Color::Rgb(220, 50, 47),
            priority_medium: Color::Rgb(203, 75, 22),
            priority_low: Color::Rgb(38, 139, 210),
            priority_none: Color::Rgb(147, 161, 161),
            status_in_progress: Color::Rgb(42, 161, 152), // Teal
            status_in_test: Color::Rgb(108, 113, 196),
            status_planned: Color::Rgb(38, 139, 210),
            status_default: Color::Rgb(181, 137, 0),
        }
    }

    // 7. Catppuccin Latte (Light)
    pub fn catppuccin_latte() -> Self {
        Self {
            name: "Catppuccin Latte",
            mode: ThemeMode::Light,
            primary: Color::Rgb(136, 57, 239),        // Mauve
            accent: Color::Rgb(254, 100, 11),         // Peach
            text: Color::Rgb(76, 79, 105),            // Text
            text_muted: Color::Rgb(140, 143, 161),    // Overlay0
            border: Color::Rgb(188, 192, 204),        // Surface1
            border_focused: Color::Rgb(30, 102, 245), // Blue
            success: Color::Rgb(64, 160, 43),         // Green
            error: Color::Rgb(210, 15, 57),           // Red
            warning: Color::Rgb(223, 142, 29),        // Yellow
            tag: Color::Rgb(234, 118, 203),           // Pink
            priority_high: Color::Rgb(210, 15, 57),
            priority_medium: Color::Rgb(254, 100, 11),
            priority_low: Color::Rgb(30, 102, 245),
            priority_none: Color::Rgb(140, 143, 161),
            status_in_progress: Color::Rgb(32, 159, 181), // Sapphire
            status_in_test: Color::Rgb(136, 57, 239),
            status_planned: Color::Rgb(30, 102, 245),
            status_default: Color::Rgb(223, 142, 29),
        }
    }

    // 8. Nord Light (Light)
    pub fn nord_light() -> Self {
        Self {
            name: "Nord Light",
            mode: ThemeMode::Light,
            primary: Color::Rgb(94, 129, 172), // Nord10 Dark Frost
            accent: Color::Rgb(136, 192, 208), // Frost Cyan
            text: Color::Rgb(46, 52, 64),      // Polar Night
            text_muted: Color::Rgb(76, 86, 106), // Polar Night
            border: Color::Rgb(216, 222, 233), // Snow Storm 1
            border_focused: Color::Rgb(94, 129, 172),
            success: Color::Rgb(163, 190, 140), // Green
            error: Color::Rgb(191, 97, 106),    // Red
            warning: Color::Rgb(208, 135, 112), // Orange
            tag: Color::Rgb(180, 142, 173),     // Purple
            priority_high: Color::Rgb(191, 97, 106),
            priority_medium: Color::Rgb(208, 135, 112),
            priority_low: Color::Rgb(94, 129, 172),
            priority_none: Color::Rgb(76, 86, 106),
            status_in_progress: Color::Rgb(136, 192, 208),
            status_in_test: Color::Rgb(180, 142, 173),
            status_planned: Color::Rgb(94, 129, 172),
            status_default: Color::Rgb(235, 203, 139),
        }
    }

    // 9. Tokyo Night Day (Light)
    pub fn tokyo_night_day() -> Self {
        Self {
            name: "Tokyo Night Day",
            mode: ThemeMode::Light,
            primary: Color::Rgb(52, 84, 138),      // Deep Tokyo Blue
            accent: Color::Rgb(150, 80, 39),       // Dark Orange
            text: Color::Rgb(52, 59, 88),          // Dark Charcoal
            text_muted: Color::Rgb(137, 144, 179), // Comment
            border: Color::Rgb(196, 200, 218),     // Border
            border_focused: Color::Rgb(52, 84, 138),
            success: Color::Rgb(56, 112, 104), // Teal / Green
            error: Color::Rgb(140, 67, 81),    // Red
            warning: Color::Rgb(143, 94, 21),  // Brown / Yellow
            tag: Color::Rgb(90, 74, 120),      // Purple
            priority_high: Color::Rgb(140, 67, 81),
            priority_medium: Color::Rgb(150, 80, 39),
            priority_low: Color::Rgb(52, 84, 138),
            priority_none: Color::Rgb(137, 144, 179),
            status_in_progress: Color::Rgb(15, 75, 110),
            status_in_test: Color::Rgb(90, 74, 120),
            status_planned: Color::Rgb(52, 84, 138),
            status_default: Color::Rgb(143, 94, 21),
        }
    }

    // 10. Gruvbox Light (Light)
    pub fn gruvbox_light() -> Self {
        Self {
            name: "Gruvbox Light",
            mode: ThemeMode::Light,
            primary: Color::Rgb(175, 58, 3),       // Rust Orange
            accent: Color::Rgb(181, 118, 20),      // Dark Yellow
            text: Color::Rgb(40, 40, 40),          // Dark0
            text_muted: Color::Rgb(124, 111, 100), // Dark4
            border: Color::Rgb(189, 174, 147),     // Light4
            border_focused: Color::Rgb(175, 58, 3),
            success: Color::Rgb(121, 116, 14), // Olive Green
            error: Color::Rgb(157, 0, 6),      // Deep Red
            warning: Color::Rgb(181, 118, 20), // Dark Yellow
            tag: Color::Rgb(143, 63, 113),     // Dark Magenta
            priority_high: Color::Rgb(157, 0, 6),
            priority_medium: Color::Rgb(181, 118, 20),
            priority_low: Color::Rgb(7, 102, 120), // Dark Cyan
            priority_none: Color::Rgb(124, 111, 100),
            status_in_progress: Color::Rgb(66, 123, 88),
            status_in_test: Color::Rgb(143, 63, 113),
            status_planned: Color::Rgb(7, 102, 120),
            status_default: Color::Rgb(181, 118, 20),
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
