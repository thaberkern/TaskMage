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
        self.tasks().into_iter().find(|t| t.id == id)
    }

    pub fn find_task_mut(&mut self, id: &str) -> Option<&mut Task> {
        self.items.iter_mut().find_map(|item| match item {
            DocumentItem::TaskItem(task) if task.id == id => Some(task),
            _ => None,
        })
    }

    pub fn toggle_task(&mut self, id: &str) -> bool {
        if let Some(task) = self.find_task_mut(id) {
            task.toggle();
            true
        } else {
            false
        }
    }

    pub fn update_task(&mut self, updated: Task) -> bool {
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
        let initial_len = self.items.len();
        self.items.retain(|item| match item {
            DocumentItem::TaskItem(task) => task.id != id,
            _ => true,
        });
        self.items.len() < initial_len
    }

    pub fn add_task(&mut self, task: Task, target_section: Option<&str>) {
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
