use crate::i18n::{Language, LanguageChoice};
use crate::ui::theme::{DarkTheme, LightTheme, Theme, ThemeMode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE_NAME: &str = ".taskmage.toml";
pub const DEFAULT_TASKS_FILE: &str = "TASKS.md";
pub const DEFAULT_SERVER_PORT: u16 = 1337;

pub fn default_server_port() -> u16 {
    DEFAULT_SERVER_PORT
}

pub fn default_statuses_for_lang(lang: Language) -> Vec<String> {
    match lang {
        Language::De => vec![
            "In Planung".to_string(),
            "Offen".to_string(),
            "In Umsetzung".to_string(),
            "In Test".to_string(),
            "Erledigt".to_string(),
        ],
        Language::En => vec![
            "Planned".to_string(),
            "To Do".to_string(),
            "In Progress".to_string(),
            "In Review".to_string(),
            "Done".to_string(),
        ],
    }
}

pub fn default_completed_status_for_lang(lang: Language) -> String {
    match lang {
        Language::De => "Erledigt".to_string(),
        Language::En => "Done".to_string(),
    }
}

pub fn default_statuses() -> Vec<String> {
    default_statuses_for_lang(LanguageChoice::Auto.resolve())
}

pub fn default_completed_status() -> String {
    default_completed_status_for_lang(LanguageChoice::Auto.resolve())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ListLayout {
    #[default]
    Horizontal,
    Vertical,
}

impl ListLayout {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Horizontal => "Nebeneinander (Horizontal)",
            Self::Vertical => "Untereinander (Vertikal)",
        }
    }

    pub fn toggle(&self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

pub const STARTER_TEMPLATE_DE: &str = r#"# Aufgaben

## Offen
- [ ] Erste Aufgabe in TaskMage ausprobieren @status("In Umsetzung") #willkommen !medium <!-- id: t-welcome -->
  Nutze [Space] zum Abhaken, [s] zum Weiterschalten des Status, [a] für neue Aufgaben, [e] zum Bearbeiten und [q] zum Beenden.
"#;

pub const STARTER_TEMPLATE_EN: &str = r#"# Tasks

## To Do
- [ ] Try out your first task in TaskMage @status("In Progress") #welcome !medium <!-- id: t-welcome -->
  Use [Space] to check off, [s] to cycle status, [a] to add tasks, [e] to edit, and [q] to quit.
"#;

pub fn starter_template_for_lang(lang: Language) -> &'static str {
    match lang {
        Language::De => STARTER_TEMPLATE_DE,
        Language::En => STARTER_TEMPLATE_EN,
    }
}

pub const STARTER_TEMPLATE: &str = STARTER_TEMPLATE_DE;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub tasks_file: String,
    #[serde(default = "default_statuses")]
    pub statuses: Vec<String>,
    #[serde(default = "default_completed_status")]
    pub completed_status: String,
    #[serde(default)]
    pub layout: ListLayout,
    #[serde(default)]
    pub language: LanguageChoice,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub dark_theme: DarkTheme,
    #[serde(default)]
    pub light_theme: LightTheme,
    #[serde(default)]
    pub hide_completed: bool,
    #[serde(default, alias = "web_server_enabled")]
    pub server_enabled: bool,
    #[serde(default = "default_server_port", alias = "web_server_port")]
    pub server_port: u16,
}

impl Default for Config {
    fn default() -> Self {
        let lang = LanguageChoice::Auto.resolve();
        Self {
            tasks_file: DEFAULT_TASKS_FILE.to_string(),
            statuses: default_statuses_for_lang(lang),
            completed_status: default_completed_status_for_lang(lang),
            layout: ListLayout::default(),
            language: LanguageChoice::default(),
            theme: ThemeMode::default(),
            dark_theme: DarkTheme::default(),
            light_theme: LightTheme::default(),
            hide_completed: false,
            server_enabled: false,
            server_port: DEFAULT_SERVER_PORT,
        }
    }
}

impl Config {
    pub fn new(tasks_file: impl Into<String>) -> Self {
        let lang = LanguageChoice::Auto.resolve();
        Self {
            tasks_file: tasks_file.into(),
            statuses: default_statuses_for_lang(lang),
            completed_status: default_completed_status_for_lang(lang),
            layout: ListLayout::default(),
            language: LanguageChoice::default(),
            theme: ThemeMode::default(),
            dark_theme: DarkTheme::default(),
            light_theme: LightTheme::default(),
            hide_completed: false,
            server_enabled: false,
            server_port: DEFAULT_SERVER_PORT,
        }
    }

    pub fn with_statuses(mut self, statuses: Vec<String>, completed: impl Into<String>) -> Self {
        self.statuses = statuses;
        self.completed_status = completed.into();
        self
    }

    pub fn with_layout(mut self, layout: ListLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn with_language(mut self, language: LanguageChoice) -> Self {
        self.language = language;
        self
    }

    pub fn with_theme(mut self, theme: ThemeMode) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_dark_theme(mut self, theme: DarkTheme) -> Self {
        self.dark_theme = theme;
        self
    }

    pub fn with_light_theme(mut self, theme: LightTheme) -> Self {
        self.light_theme = theme;
        self
    }

    pub fn with_hide_completed(mut self, hide: bool) -> Self {
        self.hide_completed = hide;
        self
    }

    pub fn with_server(mut self, enabled: bool, port: u16) -> Self {
        self.server_enabled = enabled;
        self.server_port = port;
        self
    }

    pub fn active_theme(&self) -> Theme {
        match self.theme {
            ThemeMode::Dark => self.dark_theme.to_theme(),
            ThemeMode::Light => self.light_theme.to_theme(),
        }
    }

    /// Check if `.taskmage.toml` exists in the specified directory.
    pub fn exists_in_dir(dir: &Path) -> bool {
        dir.join(CONFIG_FILE_NAME).is_file()
    }

    /// Load `.taskmage.toml` from the specified directory if it exists.
    pub fn load_from_dir(dir: &Path) -> io::Result<Option<Self>> {
        let path = dir.join(CONFIG_FILE_NAME);
        if !path.is_file() {
            return Ok(None);
        }

        let content = fs::read_to_string(&path)?;
        let config: Config =
            toml::from_str(&content).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(Some(config))
    }

    /// Save this configuration as `.taskmage.toml` into the specified directory.
    pub fn save_to_dir(&self, dir: &Path) -> io::Result<()> {
        let path = dir.join(CONFIG_FILE_NAME);
        let content = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, content)
    }
}

/// Initializes a markdown tasks file with the default starter template if it does not already exist.
pub fn init_tasks_file(path: &Path) -> io::Result<bool> {
    init_tasks_file_with_lang(path, LanguageChoice::Auto.resolve())
}

/// Initializes a markdown tasks file with a language-specific starter template if it does not already exist.
pub fn init_tasks_file_with_lang(path: &Path, lang: Language) -> io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, starter_template_for_lang(lang))?;
    Ok(true)
}

#[derive(Debug, PartialEq, Eq)]
pub enum PathResolution {
    /// An explicit target path was resolved (either via CLI flag or existing config).
    Resolved(PathBuf),
    /// First-start detected: no CLI flag provided and no config file exists yet.
    NeedsOnboarding,
}

/// Resolves which markdown file to use or determines if first-start onboarding is needed.
pub fn resolve_tasks_path(
    cli_file: Option<&str>,
    working_dir: &Path,
) -> io::Result<PathResolution> {
    if let Some(file_str) = cli_file {
        let path = if Path::new(file_str).is_absolute() {
            PathBuf::from(file_str)
        } else {
            working_dir.join(file_str)
        };
        return Ok(PathResolution::Resolved(path));
    }

    if let Some(config) = Config::load_from_dir(working_dir)? {
        let path = if Path::new(&config.tasks_file).is_absolute() {
            PathBuf::from(&config.tasks_file)
        } else {
            working_dir.join(&config.tasks_file)
        };
        return Ok(PathResolution::Resolved(path));
    }

    Ok(PathResolution::NeedsOnboarding)
}
