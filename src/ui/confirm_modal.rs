use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmFocus {
    Confirm,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmAction {
    DeleteTask { task_id: String, task_title: String },
    PurgeCompleted { count: usize },
}

#[derive(Debug, Clone)]
pub struct ConfirmModalState {
    pub task_id: String,
    pub task_title: String,
    pub action: ConfirmAction,
    pub focus: ConfirmFocus,
}

impl ConfirmModalState {
    pub fn new(task_id: impl Into<String>, task_title: impl Into<String>) -> Self {
        let id = task_id.into();
        let title = task_title.into();
        Self {
            task_id: id.clone(),
            task_title: title.clone(),
            action: ConfirmAction::DeleteTask {
                task_id: id,
                task_title: title,
            },
            focus: ConfirmFocus::Cancel,
        }
    }

    pub fn new_purge(count: usize) -> Self {
        Self {
            task_id: String::new(),
            task_title: String::new(),
            action: ConfirmAction::PurgeCompleted { count },
            focus: ConfirmFocus::Cancel,
        }
    }

    pub fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            ConfirmFocus::Confirm => ConfirmFocus::Cancel,
            ConfirmFocus::Cancel => ConfirmFocus::Confirm,
        };
    }
}

pub fn render(
    state: &ConfirmModalState,
    messages: &crate::i18n::Messages,
    theme: &crate::ui::theme::Theme,
    frame: &mut Frame,
) {
    let area = frame.area();

    let popup_width = 56.min(area.width.saturating_sub(4));
    let popup_height = 10.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let (title, prompt_lines) = match &state.action {
        ConfirmAction::DeleteTask { task_title, .. } => (
            messages.confirm_del_title(),
            vec![
                Line::from(Span::styled(
                    messages.confirm_del_prompt(),
                    Style::default().fg(theme.text),
                )),
                Line::from(Span::styled(
                    format!("»{}«", task_title),
                    Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                )),
            ],
        ),
        ConfirmAction::PurgeCompleted { count } => (
            messages.confirm_purge_title(),
            vec![
                Line::from(Span::styled(
                    messages.confirm_purge_prompt(),
                    Style::default().fg(theme.text),
                )),
                Line::from(Span::styled(
                    messages.confirm_purge_count(*count),
                    Style::default()
                        .fg(theme.error)
                        .add_modifier(Modifier::BOLD),
                )),
            ],
        ),
    };

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            title,
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.error));

    frame.render_widget(block, popup_area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2), // Prompt message
            Constraint::Length(1), // Spacer
            Constraint::Length(3), // Buttons
        ])
        .split(popup_area);

    let prompt = Paragraph::new(prompt_lines).alignment(Alignment::Center);
    frame.render_widget(prompt, inner_chunks[0]);

    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner_chunks[2]);

    let delete_style = if state.focus == ConfirmFocus::Confirm {
        Style::default()
            .fg(Color::White)
            .bg(theme.error)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.error)
    };

    let delete_btn = Paragraph::new(Line::from(messages.confirm_btn_delete()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(delete_style),
        );
    frame.render_widget(delete_btn, btn_chunks[0]);

    let cancel_style = if state.focus == ConfirmFocus::Cancel {
        Style::default()
            .fg(Color::Black)
            .bg(theme.text)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text)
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
