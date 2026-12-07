use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingFocus {
    Input,
    SaveButton,
    CancelButton,
}

#[derive(Debug, Clone)]
pub struct OnboardingState {
    pub input: String,
    pub focus: OnboardingFocus,
    pub error_message: Option<String>,
}

impl Default for OnboardingState {
    fn default() -> Self {
        Self {
            input: "TASKS.md".to_string(),
            focus: OnboardingFocus::Input,
            error_message: None,
        }
    }
}

impl OnboardingState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_focus(&mut self) {
        self.focus = match self.focus {
            OnboardingFocus::Input => OnboardingFocus::SaveButton,
            OnboardingFocus::SaveButton => OnboardingFocus::CancelButton,
            OnboardingFocus::CancelButton => OnboardingFocus::Input,
        };
    }

    pub fn prev_focus(&mut self) {
        self.focus = match self.focus {
            OnboardingFocus::Input => OnboardingFocus::CancelButton,
            OnboardingFocus::SaveButton => OnboardingFocus::Input,
            OnboardingFocus::CancelButton => OnboardingFocus::SaveButton,
        };
    }
}

pub fn render(
    state: &OnboardingState,
    messages: &crate::i18n::Messages,
    theme: &crate::ui::theme::Theme,
    frame: &mut Frame,
) {
    let area = frame.area();

    // Center popup calculation
    let popup_width = 64.min(area.width.saturating_sub(4));
    let popup_height = 16.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let main_block = Block::default()
        .title(Line::from(vec![
            Span::styled(
                format!(" ✨ TaskMage v{} ", env!("CARGO_PKG_VERSION")),
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(messages.onboarding_title(), Style::default().fg(theme.text)),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    frame.render_widget(main_block, popup_area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3), // Description
            Constraint::Length(3), // Input box
            Constraint::Length(1), // Error / hints
            Constraint::Length(3), // Buttons
        ])
        .split(popup_area);

    // 1. Description
    let desc = Paragraph::new(vec![
        Line::from(Span::styled(
            messages.onboarding_desc_1(),
            Style::default().fg(theme.text),
        )),
        Line::from(Span::styled(
            messages.onboarding_desc_2(),
            Style::default().fg(theme.text_muted),
        )),
    ])
    .alignment(Alignment::Left);
    frame.render_widget(desc, inner_chunks[0]);

    // 2. Input box
    let input_border_color = if state.focus == OnboardingFocus::Input {
        theme.border_focused
    } else {
        theme.border
    };

    let input_block = Block::default()
        .title(messages.onboarding_input_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(input_border_color));

    let cursor_style = if state.focus == OnboardingFocus::Input {
        Style::default().fg(Color::Black).bg(Color::Yellow)
    } else {
        Style::default().fg(theme.text)
    };

    let display_text = if state.input.is_empty() && state.focus != OnboardingFocus::Input {
        Line::from(Span::styled(
            "z.B. TASKS.md",
            Style::default().fg(theme.text_muted),
        ))
    } else {
        Line::from(vec![
            Span::styled(&state.input, Style::default().fg(theme.text)),
            if state.focus == OnboardingFocus::Input {
                Span::styled(" ", cursor_style)
            } else {
                Span::raw("")
            },
        ])
    };

    let input_paragraph = Paragraph::new(display_text).block(input_block);
    frame.render_widget(input_paragraph, inner_chunks[1]);

    // 3. Error / Hint line
    if let Some(err) = &state.error_message {
        let err_line = Paragraph::new(Line::from(Span::styled(
            err,
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )));
        frame.render_widget(err_line, inner_chunks[2]);
    } else {
        let hint_line = Paragraph::new(Line::from(vec![
            Span::styled("Navigation: ", Style::default().fg(theme.text_muted)),
            Span::styled("[Tab]", Style::default().fg(theme.primary)),
            Span::styled(" Fokus wechseln  ", Style::default().fg(theme.text_muted)),
            Span::styled("[Enter]", Style::default().fg(theme.primary)),
            Span::styled(" Bestätigen  ", Style::default().fg(theme.text_muted)),
            Span::styled("[Esc/q]", Style::default().fg(theme.primary)),
            Span::styled(" Beenden", Style::default().fg(theme.text_muted)),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(hint_line, inner_chunks[2]);
    }

    // 4. Buttons row
    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner_chunks[3]);

    let save_style = if state.focus == OnboardingFocus::SaveButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.success)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.success)
    };

    let save_btn = Paragraph::new(Line::from(messages.onboarding_btn_save()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(save_style),
        );
    frame.render_widget(save_btn, btn_chunks[0]);

    let cancel_style = if state.focus == OnboardingFocus::CancelButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.error)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.error)
    };

    let cancel_btn = Paragraph::new(Line::from(messages.onboarding_btn_cancel()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(cancel_style),
        );
    frame.render_widget(cancel_btn, btn_chunks[1]);
}
