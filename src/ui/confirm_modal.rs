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

#[derive(Debug, Clone)]
pub struct ConfirmModalState {
    pub task_id: String,
    pub task_title: String,
    pub focus: ConfirmFocus,
}

impl ConfirmModalState {
    pub fn new(task_id: impl Into<String>, task_title: impl Into<String>) -> Self {
        Self {
            task_id: task_id.into(),
            task_title: task_title.into(),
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

    let popup_width = 54.min(area.width.saturating_sub(4));
    let popup_height = 10.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            messages.confirm_del_title(),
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

    let prompt = Paragraph::new(vec![
        Line::from(Span::styled(
            messages.confirm_del_prompt(),
            Style::default().fg(theme.text),
        )),
        Line::from(Span::styled(
            format!("»{}«", state.task_title),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
    ])
    .alignment(Alignment::Center);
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
