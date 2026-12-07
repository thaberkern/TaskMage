use crate::config::ListLayout;
use crate::i18n::{LanguageChoice, Messages};
use crate::ui::theme::{Theme, ThemeMode};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsFocus {
    LayoutToggle,
    ThemeToggle,
    LanguageToggle,
    StatusList,
    SaveButton,
    BackButton,
}

#[derive(Debug, Clone)]
pub struct StatusDialogState {
    pub is_new: bool,
    pub input: String,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SettingsState {
    pub layout: ListLayout,
    pub theme: ThemeMode,
    pub language: LanguageChoice,
    pub statuses: Vec<String>,
    pub completed_status: String,
    pub selected_index: usize,
    pub focus: SettingsFocus,
    pub editing_dialog: Option<StatusDialogState>,
    pub status_message: Option<String>,
}

impl SettingsState {
    pub fn new(
        layout: ListLayout,
        theme: ThemeMode,
        language: LanguageChoice,
        statuses: Vec<String>,
        completed_status: String,
    ) -> Self {
        Self {
            layout,
            theme,
            language,
            statuses,
            completed_status,
            selected_index: 0,
            focus: SettingsFocus::LayoutToggle,
            editing_dialog: None,
            status_message: None,
        }
    }

    pub fn toggle_layout(&mut self) {
        self.layout = self.layout.toggle();
        self.status_message = Some(format!("Layout: {}", self.layout.label()));
    }

    pub fn toggle_theme(&mut self) {
        self.theme = self.theme.toggle();
        self.status_message = Some(format!("Theme: {}", self.theme.label()));
    }

    pub fn cycle_language(&mut self) {
        self.language = match self.language {
            LanguageChoice::Auto => LanguageChoice::De,
            LanguageChoice::De => LanguageChoice::En,
            LanguageChoice::En => LanguageChoice::Auto,
        };
        self.status_message = Some(format!("Language: {}", self.language.label()));
    }

    pub fn move_selected_up(&mut self) {
        if self.selected_index > 0 && self.selected_index < self.statuses.len() {
            self.statuses
                .swap(self.selected_index, self.selected_index - 1);
            self.selected_index -= 1;
            self.status_message = Some("Order changed.".to_string());
        }
    }

    pub fn move_selected_down(&mut self) {
        if !self.statuses.is_empty() && self.selected_index < self.statuses.len() - 1 {
            self.statuses
                .swap(self.selected_index, self.selected_index + 1);
            self.selected_index += 1;
            self.status_message = Some("Order changed.".to_string());
        }
    }

    pub fn set_selected_as_completed(&mut self) {
        if let Some(st) = self.statuses.get(self.selected_index) {
            self.completed_status = st.clone();
            self.status_message = Some(format!("'{st}' set as completed status."));
        }
    }

    pub fn remove_selected(&mut self, messages: &Messages) -> bool {
        if self.statuses.len() <= 2 {
            self.status_message = Some(messages.settings_err_min_statuses().to_string());
            return false;
        }

        let removed = self.statuses.remove(self.selected_index);
        if self.completed_status == removed
            && let Some(last) = self.statuses.last()
        {
            self.completed_status = last.clone();
        }

        if self.selected_index >= self.statuses.len() && !self.statuses.is_empty() {
            self.selected_index = self.statuses.len() - 1;
        }

        self.status_message = Some(format!("Status '{removed}' removed."));
        true
    }

    pub fn open_add_dialog(&mut self) {
        self.editing_dialog = Some(StatusDialogState {
            is_new: true,
            input: String::new(),
            error_message: None,
        });
    }

    pub fn open_edit_dialog(&mut self) {
        if let Some(current) = self.statuses.get(self.selected_index) {
            self.editing_dialog = Some(StatusDialogState {
                is_new: false,
                input: current.clone(),
                error_message: None,
            });
        }
    }

    pub fn confirm_dialog(&mut self, messages: &Messages) -> bool {
        let Some(dialog) = &mut self.editing_dialog else {
            return false;
        };

        let trimmed = dialog.input.trim().to_string();
        if trimmed.is_empty() {
            dialog.error_message = Some(messages.settings_err_empty().to_string());
            return false;
        }

        if dialog.is_new {
            if self
                .statuses
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&trimmed))
            {
                dialog.error_message = Some(messages.settings_err_exists().to_string());
                return false;
            }
            self.statuses.push(trimmed.clone());
            self.selected_index = self.statuses.len() - 1;
            self.status_message = Some(format!("Status '{trimmed}' added."));
        } else {
            let old_name = self.statuses[self.selected_index].clone();
            if self.completed_status == old_name {
                self.completed_status = trimmed.clone();
            }
            self.statuses[self.selected_index] = trimmed.clone();
            self.status_message = Some(format!("Status renamed to '{trimmed}'."));
        }

        self.editing_dialog = None;
        true
    }

    pub fn cancel_dialog(&mut self) {
        self.editing_dialog = None;
    }
}

pub fn render(state: &SettingsState, messages: &Messages, theme: &Theme, frame: &mut Frame) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Layout Setting
            Constraint::Length(3), // Theme Setting
            Constraint::Length(3), // Language Setting
            Constraint::Min(6),    // Statuses & Help
            Constraint::Length(3), // Action buttons
            Constraint::Length(3), // Dedicated Footer
        ])
        .split(area);

    // 1. Header
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" ⚙️ TaskMage v{} ", env!("CARGO_PKG_VERSION")),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("• ", Style::default().fg(theme.text_muted)),
        Span::styled(
            messages.settings_header(),
            Style::default().fg(theme.accent),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Layout Orientation Setting
    let is_layout_focused = state.focus == SettingsFocus::LayoutToggle;
    let layout_border = if is_layout_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let is_horiz = state.layout == ListLayout::Horizontal;
    let is_vert = state.layout == ListLayout::Vertical;

    let horiz_style = if is_horiz {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let vert_style = if is_vert {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let layout_line = Line::from(vec![
        Span::styled(
            messages.settings_layout_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(messages.settings_layout_horiz(), horiz_style),
        Span::raw("   "),
        Span::styled(messages.settings_layout_vert(), vert_style),
        Span::styled(
            messages.settings_layout_hint(),
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let layout_block = Block::default()
        .title(messages.settings_layout_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(layout_border));
    let layout_p = Paragraph::new(layout_line).block(layout_block);
    frame.render_widget(layout_p, chunks[1]);

    // 3. Theme Setting
    let is_theme_focused = state.focus == SettingsFocus::ThemeToggle;
    let theme_border = if is_theme_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let is_dark = state.theme == ThemeMode::Dark;
    let is_light = state.theme == ThemeMode::Light;

    let dark_style = if is_dark {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let light_style = if is_light {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let theme_line = Line::from(vec![
        Span::styled(
            messages.settings_theme_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(messages.settings_theme_dark(), dark_style),
        Span::raw("   "),
        Span::styled(messages.settings_theme_light(), light_style),
        Span::styled(
            messages.settings_layout_hint(),
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let theme_block = Block::default()
        .title(messages.settings_theme_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme_border));
    let theme_p = Paragraph::new(theme_line).block(theme_block);
    frame.render_widget(theme_p, chunks[2]);

    // 4. Language Setting
    let is_lang_focused = state.focus == SettingsFocus::LanguageToggle;
    let lang_border = if is_lang_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let auto_style = if state.language == LanguageChoice::Auto {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let de_style = if state.language == LanguageChoice::De {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let en_style = if state.language == LanguageChoice::En {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let lang_line = Line::from(vec![
        Span::styled(
            messages.settings_lang_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(" [ 1: Auto (System) ] ", auto_style),
        Span::raw("   "),
        Span::styled(" [ 2: Deutsch ] ", de_style),
        Span::raw("   "),
        Span::styled(" [ 3: English ] ", en_style),
        Span::styled(
            "  (Toggle with [Space/1/2/3])",
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let lang_block = Block::default()
        .title(messages.settings_lang_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(lang_border));
    let lang_p = Paragraph::new(lang_line).block(lang_block);
    frame.render_widget(lang_p, chunks[3]);

    // 5. Status List & Help Box
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[4]);

    let is_list_focused = state.focus == SettingsFocus::StatusList;
    let list_border = if is_list_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let items: Vec<ListItem> = state
        .statuses
        .iter()
        .enumerate()
        .map(|(i, status_name)| {
            let is_selected = i == state.selected_index && is_list_focused;
            let is_completed = status_name == &state.completed_status;

            let prefix = if is_selected { "▶ " } else { "  " };

            let name_style = if is_selected {
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text)
            };

            let mut spans = vec![
                Span::styled(prefix, Style::default().fg(theme.accent)),
                Span::styled(
                    format!("{}. ", i + 1),
                    Style::default().fg(theme.text_muted),
                ),
                Span::styled(status_name, name_style),
            ];

            if is_completed {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    messages.settings_completed_badge(),
                    Style::default()
                        .fg(theme.success)
                        .add_modifier(Modifier::BOLD),
                ));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list_block = Block::default()
        .title(messages.settings_pipeline_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(list_border));

    let list = List::new(items).block(list_block);
    frame.render_widget(list, body_chunks[0]);

    // Instructions Box
    let help_block = Block::default()
        .title(messages.settings_help_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.text_muted));

    let help_text = vec![
        Line::from(Span::styled(
            "Status Pipeline:",
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(
                " [a] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Add new status", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                " [e] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Rename selected status", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                " [d] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Remove selected status", Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Sequence & Completion:",
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(
                " [K] / [Shift+↑] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Move status up", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                " [J] / [Shift+↓] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Move status down", Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                " [Space] ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Mark as completed status [✓]",
                Style::default().fg(theme.text),
            ),
        ]),
    ];

    let help_p = Paragraph::new(help_text).block(help_block);
    frame.render_widget(help_p, body_chunks[1]);

    // 6. Buttons Row
    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[5]);

    let save_style = if state.focus == SettingsFocus::SaveButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.success)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.success)
    };

    let save_btn = Paragraph::new(Line::from(messages.settings_btn_save()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(save_style),
        );
    frame.render_widget(save_btn, btn_chunks[0]);

    let back_style = if state.focus == SettingsFocus::BackButton {
        Style::default()
            .fg(Color::Black)
            .bg(theme.text)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text)
    };

    let back_btn = Paragraph::new(Line::from(messages.settings_btn_back()))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(back_style),
        );
    frame.render_widget(back_btn, btn_chunks[1]);

    // 7. Dedicated Footer
    let footer_block = Block::default()
        .title(" ⌨️ Shortcuts ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let footer_line = if let Some(msg) = &state.status_message {
        Line::from(vec![
            Span::styled(" ℹ️  ", Style::default().fg(theme.primary)),
            Span::styled(
                msg,
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled(
                "[Tab] ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Focus  ", Style::default().fg(theme.text)),
            Span::styled(
                "[Space] ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Toggle  ", Style::default().fg(theme.text)),
            Span::styled(
                "[Enter] ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Save  ", Style::default().fg(theme.text)),
            Span::styled(
                "[Esc/q/c] ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Return to Tasks", Style::default().fg(theme.text)),
        ])
    };

    let footer_p = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer_p, chunks[6]);

    // 8. Floating Sub-Dialog (if active)
    if let Some(dialog) = &state.editing_dialog {
        render_sub_dialog(dialog, messages, theme, frame);
    }
}

fn render_sub_dialog(
    dialog: &StatusDialogState,
    messages: &Messages,
    theme: &Theme,
    frame: &mut Frame,
) {
    let area = frame.area();
    let width = 50.min(area.width.saturating_sub(4));
    let height = 9.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    let popup_area = Rect::new(x, y, width, height);

    frame.render_widget(Clear, popup_area);

    let title = if dialog.is_new {
        messages.settings_dialog_add_title()
    } else {
        messages.settings_dialog_edit_title()
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    frame.render_widget(block, popup_area);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(3), Constraint::Length(1)])
        .split(popup_area);

    let input_block = Block::default()
        .title(" Name ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_focused));

    let text = format!("{}▏", dialog.input);
    let p = Paragraph::new(text)
        .style(Style::default().fg(theme.text))
        .block(input_block);
    frame.render_widget(p, inner[0]);

    if let Some(err) = &dialog.error_message {
        let err_p = Paragraph::new(Line::from(Span::styled(
            err,
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )));
        frame.render_widget(err_p, inner[1]);
    } else {
        let hint_p = Paragraph::new(Line::from(vec![
            Span::styled("[Enter]", Style::default().fg(theme.primary)),
            Span::styled(" Confirm  ", Style::default().fg(theme.text_muted)),
            Span::styled("[Esc]", Style::default().fg(theme.primary)),
            Span::styled(" Cancel", Style::default().fg(theme.text_muted)),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(hint_p, inner[1]);
    }
}
