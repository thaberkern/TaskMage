use crate::domain::{Priority, Task, TaskStatus};
use crate::i18n::Messages;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFormFocus {
    Title,
    DueDate,
    Tags,
    Status,
    Priority,
    Section,
    Notes,
    SaveButton,
    CancelButton,
}

impl TaskFormFocus {
    pub fn next(self) -> Self {
        match self {
            Self::Title => Self::DueDate,
            Self::DueDate => Self::Tags,
            Self::Tags => Self::Status,
            Self::Status => Self::Priority,
            Self::Priority => Self::Section,
            Self::Section => Self::Notes,
            Self::Notes => Self::SaveButton,
            Self::SaveButton => Self::CancelButton,
            Self::CancelButton => Self::Title,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Title => Self::CancelButton,
            Self::DueDate => Self::Title,
            Self::Tags => Self::DueDate,
            Self::Status => Self::Tags,
            Self::Priority => Self::Status,
            Self::Section => Self::Priority,
            Self::Notes => Self::Section,
            Self::SaveButton => Self::Notes,
            Self::CancelButton => Self::SaveButton,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TaskFormState {
    pub task_id: Option<String>,
    pub completed: bool,
    pub selected_status: String,
    pub available_statuses: Vec<String>,
    pub title: String,
    pub due_date: String,
    pub tags_input: String,
    pub priority: Priority,
    pub section: String,
    pub notes: String,
    pub focus: TaskFormFocus,
    pub error_message: Option<String>,
}

impl TaskFormState {
    pub fn for_new_task(statuses: Vec<String>) -> Self {
        let initial_status = statuses
            .first()
            .cloned()
            .unwrap_or_else(|| "Offen".to_string());

        Self {
            task_id: None,
            completed: false,
            selected_status: initial_status,
            available_statuses: statuses,
            title: String::new(),
            due_date: String::new(),
            tags_input: String::new(),
            priority: Priority::None,
            section: String::new(),
            notes: String::new(),
            focus: TaskFormFocus::Title,
            error_message: None,
        }
    }

    pub fn for_edit_task(task: &Task, statuses: Vec<String>) -> Self {
        let tags_str = task
            .tags
            .iter()
            .map(|t| {
                if t.starts_with('#') {
                    t.clone()
                } else {
                    format!("#{t}")
                }
            })
            .collect::<Vec<_>>()
            .join(" ");

        Self {
            task_id: Some(task.id.clone()),
            completed: task.completed,
            selected_status: task.status.to_string(),
            available_statuses: statuses,
            title: task.title.clone(),
            due_date: task.due_date.clone().unwrap_or_default(),
            tags_input: tags_str,
            priority: task.priority,
            section: task.section.clone().unwrap_or_default(),
            notes: task.notes.clone(),
            focus: TaskFormFocus::Title,
            error_message: None,
        }
    }

    pub fn to_task(&self) -> Task {
        let clean_tags: Vec<String> = self
            .tags_input
            .split(&[' ', ','][..])
            .map(|s| s.trim().trim_start_matches('#').to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let mut task = Task::new(&self.title)
            .with_completed(self.completed)
            .with_status(TaskStatus::new(&self.selected_status))
            .with_priority(self.priority)
            .with_tags(clean_tags)
            .with_due_date(&self.due_date)
            .with_notes(&self.notes);

        if let Some(id) = &self.task_id {
            task = task.with_id(id);
        }

        if !self.section.trim().is_empty() {
            task = task.with_section(&self.section);
        }

        task
    }

    pub fn cycle_status_forward(&mut self) {
        if self.available_statuses.is_empty() {
            return;
        }
        let pos = self
            .available_statuses
            .iter()
            .position(|s| s.eq_ignore_ascii_case(&self.selected_status));
        let next_pos = match pos {
            Some(i) => (i + 1) % self.available_statuses.len(),
            None => 0,
        };
        self.selected_status = self.available_statuses[next_pos].clone();
    }

    pub fn cycle_status_backward(&mut self) {
        if self.available_statuses.is_empty() {
            return;
        }
        let pos = self
            .available_statuses
            .iter()
            .position(|s| s.eq_ignore_ascii_case(&self.selected_status));
        let prev_pos = match pos {
            Some(0) | None => self.available_statuses.len() - 1,
            Some(i) => i - 1,
        };
        self.selected_status = self.available_statuses[prev_pos].clone();
    }

    pub fn cycle_priority_forward(&mut self) {
        self.priority = match self.priority {
            Priority::None => Priority::Low,
            Priority::Low => Priority::Medium,
            Priority::Medium => Priority::High,
            Priority::High => Priority::None,
        };
    }

    pub fn cycle_priority_backward(&mut self) {
        self.priority = match self.priority {
            Priority::None => Priority::High,
            Priority::Low => Priority::None,
            Priority::Medium => Priority::Low,
            Priority::High => Priority::Medium,
        };
    }
}

pub fn render(
    state: &TaskFormState,
    messages: &Messages,
    theme: &crate::ui::theme::Theme,
    frame: &mut Frame,
) {
    let area = frame.area();

    let popup_width = 76.min(area.width.saturating_sub(4));
    let popup_height = 28.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let modal_title = if state.task_id.is_some() {
        messages.modal_edit_title()
    } else {
        messages.modal_add_title()
    };

    let main_block = Block::default()
        .title(Line::from(vec![Span::styled(
            modal_title,
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    frame.render_widget(main_block, popup_area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Title
            Constraint::Length(3), // Due Date
            Constraint::Length(3), // Tags
            Constraint::Length(3), // Status pills
            Constraint::Length(3), // Priority pills
            Constraint::Length(3), // Section
            Constraint::Min(3),    // Notes
            Constraint::Length(1), // Error line
            Constraint::Length(3), // Action buttons
        ])
        .split(popup_area);

    // 1. Title
    render_input_field(
        messages.field_title(),
        &state.title,
        state.focus == TaskFormFocus::Title,
        theme,
        inner_chunks[0],
        frame,
    );

    // 2. Due Date
    render_input_field(
        messages.field_due_date(),
        &state.due_date,
        state.focus == TaskFormFocus::DueDate,
        theme,
        inner_chunks[1],
        frame,
    );

    // 3. Tags
    render_input_field(
        messages.field_tags(),
        &state.tags_input,
        state.focus == TaskFormFocus::Tags,
        theme,
        inner_chunks[2],
        frame,
    );

    // 4. Status Pills
    render_status_pills(
        messages.field_status(),
        &state.selected_status,
        &state.available_statuses,
        state.focus == TaskFormFocus::Status,
        theme,
        inner_chunks[3],
        frame,
    );

    // 5. Priority Pills
    render_priority_pills(
        messages.field_priority(),
        state.priority,
        state.focus == TaskFormFocus::Priority,
        theme,
        inner_chunks[4],
        frame,
    );

    // 6. Section
    render_input_field(
        messages.field_section(),
        &state.section,
        state.focus == TaskFormFocus::Section,
        theme,
        inner_chunks[5],
        frame,
    );

    // 7. Notes
    render_input_field(
        messages.field_notes(),
        &state.notes,
        state.focus == TaskFormFocus::Notes,
        theme,
        inner_chunks[6],
        frame,
    );

    // 8. Error line / Hints
    if let Some(err) = &state.error_message {
        let err_p = Paragraph::new(Line::from(Span::styled(
            err,
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )));
        frame.render_widget(err_p, inner_chunks[7]);
    } else {
        let hint_p = Paragraph::new(Line::from(vec![
            Span::styled("[Tab]", Style::default().fg(theme.primary)),
            Span::styled(" Switch  ", Style::default().fg(theme.text_muted)),
            Span::styled("[←/→/Space]", Style::default().fg(theme.primary)),
            Span::styled(" Select  ", Style::default().fg(theme.text_muted)),
            Span::styled("[Enter]", Style::default().fg(theme.primary)),
            Span::styled(" Save", Style::default().fg(theme.text_muted)),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(hint_p, inner_chunks[7]);
    }

    // 9. Buttons
    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner_chunks[8]);

    let save_style = if state.focus == TaskFormFocus::SaveButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.success)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.success)
    };

    let save_btn = Paragraph::new(Line::from(messages.btn_save()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(save_style),
        );
    frame.render_widget(save_btn, btn_chunks[0]);

    let cancel_style = if state.focus == TaskFormFocus::CancelButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.error)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.error)
    };

    let cancel_btn = Paragraph::new(Line::from(messages.btn_cancel()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(cancel_style),
        );
    frame.render_widget(cancel_btn, btn_chunks[1]);
}

fn render_input_field(
    title: &str,
    value: &str,
    is_focused: bool,
    theme: &crate::ui::theme::Theme,
    area: Rect,
    frame: &mut Frame,
) {
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border
    };
    let block = Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color));

    let cursor = if is_focused { "▏" } else { "" };
    let text = format!("{value}{cursor}");
    let p = Paragraph::new(text)
        .style(Style::default().fg(theme.text))
        .block(block);
    frame.render_widget(p, area);
}

fn render_status_pills(
    title: &str,
    current_status: &str,
    available: &[String],
    is_focused: bool,
    theme: &crate::ui::theme::Theme,
    area: Rect,
    frame: &mut Frame,
) {
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border
    };
    let block = Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color));

    let spans: Vec<Span> = available
        .iter()
        .flat_map(|st| {
            let is_active = st.eq_ignore_ascii_case(current_status);
            let style = if is_active {
                Style::default()
                    .fg(Color::Black)
                    .bg(theme.primary)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.primary)
            };

            vec![
                Span::raw(" "),
                Span::styled(format!("[ {st} ]"), style),
                Span::raw(" "),
            ]
        })
        .collect();

    let p = Paragraph::new(Line::from(spans))
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(p, area);
}

fn render_priority_pills(
    title: &str,
    current_pri: Priority,
    is_focused: bool,
    theme: &crate::ui::theme::Theme,
    area: Rect,
    frame: &mut Frame,
) {
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border
    };
    let block = Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color));

    let pills = [
        (Priority::None, " None ", theme.priority_none),
        (Priority::Low, " Low ", theme.priority_low),
        (Priority::Medium, " Medium ", theme.priority_medium),
        (Priority::High, " High ", theme.priority_high),
    ];

    let spans: Vec<Span> = pills
        .iter()
        .flat_map(|(pri, label, col)| {
            let is_active = *pri == current_pri;
            let style = if is_active {
                Style::default()
                    .fg(Color::Black)
                    .bg(*col)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(*col)
            };

            vec![
                Span::raw(" "),
                Span::styled(format!("[{label}]"), style),
                Span::raw(" "),
            ]
        })
        .collect();

    let p = Paragraph::new(Line::from(spans))
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(p, area);
}
