use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE_NAME: &str = ".taskmage.toml";
pub const DEFAULT_TASKS_FILE: &str = "TASKS.md";

pub fn default_statuses() -> Vec<String> {
    vec![
        "In Planung".to_string(),
        "Offen".to_string(),
        "In Umsetzung".to_string(),
        "In Test".to_string(),
        "Erledigt".to_string(),
    ]
}

pub fn default_completed_status() -> String {
    "Erledigt".to_string()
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

pub const STARTER_TEMPLATE: &str = r#"# Aufgaben

## Offen
- [ ] Erste Aufgabe in TaskMage ausprobieren @status("In Umsetzung") #willkommen !medium <!-- id: t-welcome -->
  Willkommen bei TaskMage! Nutze [Space] zum Abhaken, [s] zum Weiterschalten des Status, [a] für neue Aufgaben, [e] zum Bearbeiten und [q] zum Beenden.
"#;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub tasks_file: String,
    #[serde(default = "default_statuses")]
    pub statuses: Vec<String>,
    #[serde(default = "default_completed_status")]
    pub completed_status: String,
    #[serde(default)]
    pub layout: ListLayout,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tasks_file: DEFAULT_TASKS_FILE.to_string(),
            statuses: default_statuses(),
            completed_status: default_completed_status(),
            layout: ListLayout::default(),
        }
    }
}

impl Config {
    pub fn new(tasks_file: impl Into<String>) -> Self {
        Self {
            tasks_file: tasks_file.into(),
            statuses: default_statuses(),
            completed_status: default_completed_status(),
            layout: ListLayout::default(),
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
    if path.exists() {
        return Ok(false);
    }

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, STARTER_TEMPLATE)?;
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
