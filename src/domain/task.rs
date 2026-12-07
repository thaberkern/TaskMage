use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn from_tag(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "!high" | "high" => Some(Priority::High),
            "!medium" | "medium" | "!med" | "med" => Some(Priority::Medium),
            "!low" | "low" => Some(Priority::Low),
            _ => Option::None,
        }
    }

    pub fn as_tag(&self) -> Option<&'static str> {
        match self {
            Priority::None => Option::None,
            Priority::Low => Some("!low"),
            Priority::Medium => Some("!medium"),
            Priority::High => Some("!high"),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Priority::None => "None",
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    pub fn all() -> &'static [Priority] {
        &[
            Priority::None,
            Priority::Low,
            Priority::Medium,
            Priority::High,
        ]
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskStatus(pub String);

impl Default for TaskStatus {
    fn default() -> Self {
        Self("Offen".to_string())
    }
}

impl TaskStatus {
    pub const OPEN: &'static str = "Offen";
    pub const DONE: &'static str = "Erledigt";

    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn open() -> Self {
        Self(Self::OPEN.to_string())
    }

    pub fn done() -> Self {
        Self(Self::DONE.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_done(&self) -> bool {
        self.0.eq_ignore_ascii_case("erledigt")
            || self.0.eq_ignore_ascii_case("done")
            || self.0.eq_ignore_ascii_case("completed")
    }

    pub fn is_done_with_target(&self, completed_status: &str) -> bool {
        self.0.eq_ignore_ascii_case(completed_status)
    }

    pub fn toggle(&mut self) {
        if self.is_done() {
            *self = Self::open();
        } else {
            *self = Self::done();
        }
    }

    pub fn cycle(&mut self, available_statuses: &[String]) {
        if available_statuses.is_empty() {
            self.toggle();
            return;
        }

        let current_pos = available_statuses
            .iter()
            .position(|s| s.eq_ignore_ascii_case(&self.0));

        let next_pos = match current_pos {
            Some(idx) => (idx + 1) % available_statuses.len(),
            None => 0,
        };

        *self = Self(available_statuses[next_pos].clone());
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<&str> for TaskStatus {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl From<String> for TaskStatus {
    fn from(s: String) -> Self {
        Self(s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub notes: String,
    pub section: Option<String>,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            title: title.into(),
            status: TaskStatus::open(),
            priority: Priority::None,
            tags: Vec::new(),
            due_date: None,
            notes: String::new(),
            section: Option::None,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }

    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_due_date(mut self, due_date: impl Into<String>) -> Self {
        let val = due_date.into();
        self.due_date = if val.trim().is_empty() {
            None
        } else {
            Some(val.trim().to_string())
        };
        self
    }

    pub fn with_notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = notes.into();
        self
    }

    pub fn with_section(mut self, section: impl Into<String>) -> Self {
        self.section = Some(section.into());
        self
    }

    pub fn toggle(&mut self) {
        self.status.toggle();
    }

    pub fn cycle_status(&mut self, statuses: &[String]) {
        self.status.cycle(statuses);
    }

    /// Sort key based on:
    /// 1. Status (Open tasks first, completed tasks last)
    /// 2. Priority (High > Medium > Low > None)
    /// 3. Due Date (Earliest first, tasks without date last)
    pub fn sort_key(&self) -> (bool, std::cmp::Reverse<Priority>, bool, Option<&str>) {
        (
            self.status.is_done(),
            std::cmp::Reverse(self.priority),
            self.due_date.is_none(),
            self.due_date.as_deref(),
        )
    }
}
