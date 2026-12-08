use super::task::Task;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DocumentItem {
    Heading {
        level: usize,
        text: String,
        raw: String,
    },
    TaskItem(Task),
    Paragraph(String),
    BlankLine,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub items: Vec<DocumentItem>,
}

impl Document {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn tasks(&self) -> Vec<&Task> {
        self.items
            .iter()
            .filter_map(|item| match item {
                DocumentItem::TaskItem(task) => Some(task),
                _ => None,
            })
            .collect()
    }

    /// Returns all tasks sorted by:
    /// 1. Status (Open tasks first, completed tasks last)
    /// 2. Priority (High > Medium > Low > None)
    /// 3. Due Date (Earliest first, tasks without date last)
    pub fn sorted_tasks(&self) -> Vec<&Task> {
        let mut tasks = self.tasks();
        tasks.sort_by_key(|t| t.sort_key());
        tasks
    }

    pub fn tasks_mut(&mut self) -> Vec<&mut Task> {
        self.items
            .iter_mut()
            .filter_map(|item| match item {
                DocumentItem::TaskItem(task) => Some(task),
                _ => None,
            })
            .collect()
    }

    pub fn find_task(&self, id: &str) -> Option<&Task> {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            return None;
        }
        self.tasks().into_iter().find(|t| t.id == trimmed)
    }

    pub fn find_task_mut(&mut self, id: &str) -> Option<&mut Task> {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            return None;
        }
        self.items.iter_mut().find_map(|item| match item {
            DocumentItem::TaskItem(task) if task.id == trimmed => Some(task),
            _ => None,
        })
    }

    pub fn toggle_task(&mut self, id: &str) -> bool {
        if id.trim().is_empty() {
            return false;
        }
        if let Some(task) = self.find_task_mut(id) {
            task.toggle();
            true
        } else {
            false
        }
    }

    pub fn update_task(&mut self, updated: Task) -> bool {
        if updated.id.trim().is_empty() {
            return false;
        }
        for item in &mut self.items {
            if let DocumentItem::TaskItem(task) = item
                && task.id == updated.id
            {
                *task = updated;
                return true;
            }
        }
        false
    }

    pub fn remove_task(&mut self, id: &str) -> bool {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            return false;
        }
        let initial_len = self.items.len();
        self.items.retain(|item| match item {
            DocumentItem::TaskItem(task) => task.id != trimmed,
            _ => true,
        });
        self.items.len() < initial_len
    }

    /// Removes all completed tasks from the document.
    /// Returns the count of removed tasks.
    pub fn remove_completed_tasks(&mut self) -> usize {
        let initial_len = self.tasks().len();
        self.items.retain(|item| match item {
            DocumentItem::TaskItem(task) => !task.completed,
            _ => true,
        });
        initial_len.saturating_sub(self.tasks().len())
    }

    /// Ensures all tasks in the document have a non-empty, unique ID.
    /// Returns true if any IDs were updated or generated.
    pub fn ensure_unique_ids(&mut self) -> bool {
        let mut changed = false;
        let mut seen = std::collections::HashSet::new();

        for item in &mut self.items {
            if let DocumentItem::TaskItem(task) = item {
                if task.id.trim().is_empty() || seen.contains(&task.id) {
                    let mut new_id = format!("t-{}", &uuid::Uuid::new_v4().to_string()[..8]);
                    while seen.contains(&new_id) {
                        new_id = format!("t-{}", &uuid::Uuid::new_v4().to_string()[..8]);
                    }
                    task.id = new_id;
                    changed = true;
                }
                seen.insert(task.id.clone());
            }
        }
        changed
    }

    pub fn add_task(&mut self, mut task: Task, target_section: Option<&str>) {
        if task.id.trim().is_empty() {
            task.id = format!("t-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        }
        if let Some(section_name) = target_section {
            let mut insert_idx = None;
            let mut inside_target = false;

            for (idx, item) in self.items.iter().enumerate() {
                if let DocumentItem::Heading { text, .. } = item {
                    if inside_target {
                        insert_idx = Some(idx);
                        break;
                    }
                    if text.trim() == section_name.trim() {
                        inside_target = true;
                    }
                }
            }

            let idx = insert_idx.unwrap_or(self.items.len());
            self.items.insert(idx, DocumentItem::TaskItem(task));
        } else {
            self.items.push(DocumentItem::TaskItem(task));
        }
    }

    pub fn sections(&self) -> Vec<String> {
        self.items
            .iter()
            .filter_map(|item| match item {
                DocumentItem::Heading { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }
}
