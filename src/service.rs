use crate::config::{
    Config, DEFAULT_TASKS_FILE, PathResolution, init_tasks_file_with_lang, resolve_tasks_path,
};
use crate::domain::{Document, Priority, Task, TaskStatus};
use crate::storage::{parse, serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

/// Headless task management service encapsulating configuration, document loading,
/// modifications, and atomic persistence without TUI dependencies.
pub struct TaskService {
    pub working_dir: PathBuf,
    pub tasks_path: PathBuf,
    pub config: Config,
    pub document: Document,
}

impl TaskService {
    /// Initializes a `TaskService` for the given directory and optional CLI file override.
    /// If no config exists, headless mode automatically provisions `.taskmage.toml`
    /// and the markdown tasks file with default starter content.
    pub fn from_working_dir(cli_file: Option<&str>, working_dir: PathBuf) -> io::Result<Self> {
        let (config, tasks_path) = match resolve_tasks_path(cli_file, &working_dir)? {
            PathResolution::Resolved(path) => {
                let loaded_config = Config::load_from_dir(&working_dir)?.unwrap_or_default();
                (loaded_config, path)
            }
            PathResolution::NeedsOnboarding => {
                let default_config = Config::default();
                let _ = default_config.save_to_dir(&working_dir);
                let default_path = working_dir.join(DEFAULT_TASKS_FILE);
                (default_config, default_path)
            }
        };

        let lang = config.language.resolve();
        init_tasks_file_with_lang(&tasks_path, lang)?;

        let content = fs::read_to_string(&tasks_path)?;
        let mut document = parse(&content);
        let ids_changed = document.ensure_unique_ids();
        if ids_changed {
            let serialized = serialize(&document);
            fs::write(&tasks_path, serialized)?;
        }

        Ok(Self {
            working_dir,
            tasks_path,
            config,
            document,
        })
    }

    /// Reload document content from the markdown file on disk.
    pub fn reload(&mut self) -> io::Result<()> {
        let content = fs::read_to_string(&self.tasks_path)?;
        let mut document = parse(&content);
        let ids_changed = document.ensure_unique_ids();
        if ids_changed {
            let serialized = serialize(&document);
            fs::write(&self.tasks_path, serialized)?;
        }
        self.document = document;
        Ok(())
    }

    /// Persist the current document state to disk.
    pub fn save(&self) -> io::Result<()> {
        let serialized = serialize(&self.document);
        fs::write(&self.tasks_path, serialized)
    }

    /// Returns all tasks sorted by:
    /// 1. Completion status (open tasks first)
    /// 2. Priority (high > medium > low > none)
    /// 3. Due date (earliest first)
    pub fn sorted_tasks(&self) -> Vec<&Task> {
        self.document.sorted_tasks()
    }

    /// Lists tasks applying optional filters for status, priority, tag, and completion status.
    pub fn list_tasks(
        &self,
        status: Option<&str>,
        priority: Option<Priority>,
        tag: Option<&str>,
        show_completed: Option<bool>,
    ) -> Vec<&Task> {
        self.sorted_tasks()
            .into_iter()
            .filter(|task| {
                if let Some(want_status) = status
                    && !task.status.as_str().eq_ignore_ascii_case(want_status)
                {
                    return false;
                }
                if let Some(want_prio) = priority
                    && task.priority != want_prio
                {
                    return false;
                }
                if let Some(want_tag) = tag {
                    let clean_needle = want_tag.trim_start_matches('#');
                    let has_tag = task
                        .tags
                        .iter()
                        .any(|t| t.trim_start_matches('#').eq_ignore_ascii_case(clean_needle));
                    if !has_tag {
                        return false;
                    }
                }
                if let Some(show_done) = show_completed
                    && !show_done
                    && task.completed
                {
                    return false;
                }
                true
            })
            .collect()
    }

    /// Look up a single task by its unique ID.
    pub fn get_task(&self, id: &str) -> Option<&Task> {
        self.document.find_task(id)
    }

    /// Add a new task to the document and persist to disk.
    #[allow(clippy::too_many_arguments)]
    pub fn add_task(
        &mut self,
        title: String,
        status: Option<String>,
        priority: Option<Priority>,
        tags: Vec<String>,
        due_date: Option<String>,
        section: Option<String>,
        notes: Option<String>,
    ) -> io::Result<Task> {
        let initial_status =
            status
                .map(TaskStatus::new)
                .unwrap_or_else(|| match self.config.statuses.first() {
                    Some(first) => TaskStatus::new(first.clone()),
                    None => TaskStatus::default(),
                });

        let mut task = Task::new(title)
            .with_status(initial_status)
            .with_priority(priority.unwrap_or(Priority::None))
            .with_tags(tags);

        if let Some(due) = due_date {
            task = task.with_due_date(due);
        }
        if let Some(n) = notes {
            task = task.with_notes(n);
        }
        if let Some(ref sec) = section {
            task = task.with_section(sec);
        }

        let task_clone = task.clone();
        self.document.add_task(task, section.as_deref());
        self.save()?;
        Ok(task_clone)
    }

    /// Update an existing task by ID with optional new field values and persist to disk.
    #[allow(clippy::too_many_arguments)]
    pub fn update_task(
        &mut self,
        id: &str,
        title: Option<String>,
        status: Option<String>,
        priority: Option<Priority>,
        tags: Option<Vec<String>>,
        due_date: Option<Option<String>>,
        notes: Option<String>,
        section: Option<String>,
        completed: Option<bool>,
    ) -> io::Result<Option<Task>> {
        let existing = match self.document.find_task(id) {
            Some(t) => t.clone(),
            None => return Ok(None),
        };

        let mut updated = existing;
        if let Some(new_title) = title {
            updated.title = new_title;
        }
        if let Some(new_status) = status {
            updated.status = TaskStatus::new(new_status);
        }
        if let Some(new_priority) = priority {
            updated.priority = new_priority;
        }
        if let Some(new_tags) = tags {
            updated.tags = new_tags;
        }
        if let Some(new_due) = due_date {
            updated.due_date = new_due.filter(|d| !d.trim().is_empty());
        }
        if let Some(new_notes) = notes {
            updated.notes = new_notes;
        }
        if let Some(new_section) = section {
            updated.section = if new_section.trim().is_empty() {
                None
            } else {
                Some(new_section)
            };
        }
        if let Some(is_done) = completed {
            updated.completed = is_done;
            if is_done && !self.config.completed_status.is_empty() {
                updated.status = TaskStatus::new(&self.config.completed_status);
            }
        }

        let ret = updated.clone();
        self.document.update_task(updated);
        self.save()?;
        Ok(Some(ret))
    }

    /// Mark a task as completed and update its workflow status to `completed_status`.
    pub fn complete_task(&mut self, id: &str) -> io::Result<Option<Task>> {
        self.update_task(
            id,
            None,
            Some(self.config.completed_status.clone()),
            None,
            None,
            None,
            None,
            None,
            Some(true),
        )
    }

    /// Toggle task completion status and persist to disk.
    pub fn toggle_task(&mut self, id: &str) -> io::Result<Option<Task>> {
        let current = match self.document.find_task(id) {
            Some(t) => t.completed,
            None => return Ok(None),
        };
        let new_state = !current;
        let new_status = if new_state {
            Some(self.config.completed_status.clone())
        } else {
            None
        };
        self.update_task(
            id,
            None,
            new_status,
            None,
            None,
            None,
            None,
            None,
            Some(new_state),
        )
    }

    /// Delete a task by ID from the document and persist to disk.
    pub fn delete_task(&mut self, id: &str) -> io::Result<bool> {
        let removed = self.document.remove_task(id);
        if removed {
            self.save()?;
        }
        Ok(removed)
    }

    /// Return available sections in the document.
    pub fn sections(&self) -> Vec<String> {
        self.document.sections()
    }
}
