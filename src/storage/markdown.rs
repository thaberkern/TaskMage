use crate::domain::{Document, DocumentItem, Priority, Task, TaskStatus};
use regex::Regex;
use std::sync::LazyLock;
use uuid::Uuid;

static TASK_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\s*)[-*]\s+\[([ xX])\]\s*(.*)$").expect("invalid task line regex")
});

static ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<!--\s*id:\s*([^>]+?)\s*-->").expect("invalid id regex"));

static STATUS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"@status\((?:"([^"]+)"|'([^']+)'|([^\s\)]+))\)"#).expect("invalid status regex")
});

static DUE_DATE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"@due\((?:"([^"]+)"|'([^']+)'|([^\s\)]+))\)"#).expect("invalid due date regex")
});

static PRIORITY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|\s)!(high|medium|med|low)\b").expect("invalid priority regex")
});

static TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)#([a-zA-Z0-9_\-]+)").expect("invalid tag regex"));

static HEADING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*)$").expect("invalid heading regex"));

/// Parse a Markdown string into a structured `Document`.
pub fn parse(input: &str) -> Document {
    let mut items = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut idx = 0;
    let mut current_section: Option<String> = None;

    while idx < lines.len() {
        let line = lines[idx];

        // 1. Check for blank lines
        if line.trim().is_empty() {
            items.push(DocumentItem::BlankLine);
            idx += 1;
            continue;
        }

        // 2. Check for headings
        if let Some(caps) = HEADING_RE.captures(line) {
            let hashes = &caps[1];
            let heading_text = caps[2].trim().to_string();
            current_section = Some(heading_text.clone());
            items.push(DocumentItem::Heading {
                level: hashes.len(),
                text: heading_text,
                raw: line.to_string(),
            });
            idx += 1;
            continue;
        }

        // 3. Check for task items
        if let Some(caps) = TASK_LINE_RE.captures(line) {
            let status_char = &caps[2];
            let raw_content = &caps[3];

            // Extract Custom Status
            let mut custom_status = None;
            let without_status = if let Some(status_caps) = STATUS_RE.captures(raw_content) {
                let name = status_caps
                    .get(1)
                    .or_else(|| status_caps.get(2))
                    .or_else(|| status_caps.get(3))
                    .map(|m| m.as_str().to_string());
                custom_status = name;
                STATUS_RE.replace_all(raw_content, "").to_string()
            } else {
                raw_content.to_string()
            };

            let status = if let Some(st) = custom_status {
                TaskStatus::new(st)
            } else if status_char == "x" || status_char == "X" {
                TaskStatus::done()
            } else {
                TaskStatus::open()
            };

            // Extract Due Date
            let mut due_date = None;
            let without_due = if let Some(due_caps) = DUE_DATE_RE.captures(&without_status) {
                let val = due_caps
                    .get(1)
                    .or_else(|| due_caps.get(2))
                    .or_else(|| due_caps.get(3))
                    .map(|m| m.as_str().to_string());
                due_date = val;
                DUE_DATE_RE.replace_all(&without_status, "").to_string()
            } else {
                without_status
            };

            // Extract ID
            let mut id = String::new();
            let without_id = if let Some(id_caps) = ID_RE.captures(&without_due) {
                id = id_caps[1].trim().to_string();
                ID_RE.replace_all(&without_due, "").to_string()
            } else {
                without_due
            };

            // Extract Priority
            let mut priority = Priority::None;
            let without_priority = if let Some(pri_caps) = PRIORITY_RE.captures(&without_id) {
                priority = Priority::from_tag(&pri_caps[1]).unwrap_or(Priority::None);
                PRIORITY_RE.replace_all(&without_id, "").to_string()
            } else {
                without_id
            };

            // Extract Tags
            let mut tags = Vec::new();
            for tag_caps in TAG_RE.captures_iter(&without_priority) {
                tags.push(tag_caps[1].to_string());
            }
            let clean_title = TAG_RE.replace_all(&without_priority, "").trim().to_string();

            // Extract indented notes
            let mut note_lines = Vec::new();
            let mut next_idx = idx + 1;
            while next_idx < lines.len() {
                let next_line = lines[next_idx];
                // Indented line (at least 2 spaces or a tab)
                if next_line.starts_with("  ") || next_line.starts_with('\t') {
                    let trimmed_note = if let Some(stripped) = next_line.strip_prefix("  ") {
                        stripped
                    } else if let Some(stripped) = next_line.strip_prefix('\t') {
                        stripped
                    } else {
                        next_line.trim_start()
                    };
                    note_lines.push(trimmed_note);
                    next_idx += 1;
                } else {
                    break;
                }
            }

            let notes = note_lines.join("\n");

            let task = Task {
                id,
                title: clean_title,
                status,
                priority,
                tags,
                due_date,
                notes,
                section: current_section.clone(),
            };

            items.push(DocumentItem::TaskItem(task));
            idx = next_idx;
            continue;
        }

        // 4. Fallback: regular paragraph line
        items.push(DocumentItem::Paragraph(line.to_string()));
        idx += 1;
    }

    Document { items }
}

/// Serialize a `Document` into a valid GFM Markdown string.
/// If any task lacks an ID, a short UUID-based ID is automatically assigned.
pub fn serialize(doc: &Document) -> String {
    let mut out = String::new();

    for (i, item) in doc.items.iter().enumerate() {
        match item {
            DocumentItem::Heading { raw, .. } => {
                out.push_str(raw);
                out.push('\n');
            }
            DocumentItem::TaskItem(task) => {
                let check = if task.status.is_done() { "x" } else { " " };
                let mut line = format!("- [{check}] {}", task.title);

                if task.status.as_str() != TaskStatus::OPEN
                    && task.status.as_str() != TaskStatus::DONE
                {
                    line.push_str(&format!(" @status(\"{}\")", task.status.as_str()));
                }

                if let Some(due) = &task.due_date {
                    line.push_str(&format!(" @due({due})"));
                }

                for tag in &task.tags {
                    let clean_tag = tag.strip_prefix('#').unwrap_or(tag);
                    line.push_str(&format!(" #{clean_tag}"));
                }

                if let Some(pri_tag) = task.priority.as_tag() {
                    line.push(' ');
                    line.push_str(pri_tag);
                }

                let id = if task.id.trim().is_empty() {
                    format!("t-{}", &Uuid::new_v4().to_string()[..8])
                } else {
                    task.id.clone()
                };
                line.push_str(&format!(" <!-- id: {id} -->"));

                out.push_str(&line);
                out.push('\n');

                if !task.notes.trim().is_empty() {
                    for note_line in task.notes.lines() {
                        out.push_str("  ");
                        out.push_str(note_line);
                        out.push('\n');
                    }
                }
            }
            DocumentItem::Paragraph(text) => {
                out.push_str(text);
                out.push('\n');
            }
            DocumentItem::BlankLine => {
                // If it's the last item and a blank line, only add newline
                if i < doc.items.len() - 1 {
                    out.push('\n');
                }
            }
        }
    }

    out
}
