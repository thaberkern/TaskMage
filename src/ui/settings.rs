use crate::config::ListLayout;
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
    pub statuses: Vec<String>,
    pub completed_status: String,
    pub selected_index: usize,
    pub focus: SettingsFocus,
    pub editing_dialog: Option<StatusDialogState>,
    pub status_message: Option<String>,
}

impl SettingsState {
    pub fn new(layout: ListLayout, statuses: Vec<String>, completed_status: String) -> Self {
        Self {
            layout,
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
        self.status_message = Some(format!("Layout geändert auf: {}", self.layout.label()));
    }

    pub fn move_selected_up(&mut self) {
        if self.selected_index > 0 && self.selected_index < self.statuses.len() {
            self.statuses
                .swap(self.selected_index, self.selected_index - 1);
            self.selected_index -= 1;
            self.status_message = Some("Reihenfolge geändert.".to_string());
        }
    }

    pub fn move_selected_down(&mut self) {
        if !self.statuses.is_empty() && self.selected_index < self.statuses.len() - 1 {
            self.statuses
                .swap(self.selected_index, self.selected_index + 1);
            self.selected_index += 1;
            self.status_message = Some("Reihenfolge geändert.".to_string());
        }
    }

    pub fn set_selected_as_completed(&mut self) {
        if let Some(st) = self.statuses.get(self.selected_index) {
            self.completed_status = st.clone();
            self.status_message = Some(format!("'{st}' als Abschluss-Status festgelegt."));
        }
    }

    pub fn remove_selected(&mut self) -> bool {
        if self.statuses.len() <= 2 {
            self.status_message =
                Some("Mindestens 2 Status-Werte müssen erhalten bleiben!".to_string());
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

        self.status_message = Some(format!("Status '{removed}' entfernt."));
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

    pub fn confirm_dialog(&mut self) -> bool {
        let Some(dialog) = &mut self.editing_dialog else {
            return false;
        };

        let trimmed = dialog.input.trim().to_string();
        if trimmed.is_empty() {
            dialog.error_message = Some("Name darf nicht leer sein!".to_string());
            return false;
        }

        if dialog.is_new {
            if self
                .statuses
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&trimmed))
            {
                dialog.error_message = Some("Status existiert bereits!".to_string());
                return false;
            }
            self.statuses.push(trimmed.clone());
            self.selected_index = self.statuses.len() - 1;
            self.status_message = Some(format!("Status '{trimmed}' hinzugefügt."));
        } else {
            let old_name = self.statuses[self.selected_index].clone();
            if self.completed_status == old_name {
                self.completed_status = trimmed.clone();
            }
            self.statuses[self.selected_index] = trimmed.clone();
            self.status_message = Some(format!("Status in '{trimmed}' umbenannt."));
        }

        self.editing_dialog = None;
        true
    }

    pub fn cancel_dialog(&mut self) {
        self.editing_dialog = None;
    }
}

pub fn render(state: &SettingsState, frame: &mut Frame) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Layout Setting
            Constraint::Min(6),    // Body (Statuses & Help)
            Constraint::Length(3), // Action buttons
            Constraint::Length(3), // Dedicated Footer
        ])
        .split(area);

    // 1. Header
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" ⚙️ TaskMage v{} ", env!("CARGO_PKG_VERSION")),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("• ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            "Einstellungen (.taskmage.toml)",
            Style::default().fg(Color::Yellow),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Layout Orientation Setting
    let is_layout_focused = state.focus == SettingsFocus::LayoutToggle;
    let layout_border_color = if is_layout_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    let is_horiz = state.layout == ListLayout::Horizontal;
    let is_vert = state.layout == ListLayout::Vertical;

    let horiz_style = if is_horiz {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let vert_style = if is_vert {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let layout_line = Line::from(vec![
        Span::styled(
            " Ausrichtung der Aufgaben & Details:  ",
            Style::default().fg(Color::White),
        ),
        Span::styled(" [ 1: Nebeneinander (Horizontal) ] ", horiz_style),
        Span::raw("   "),
        Span::styled(" [ 2: Untereinander (Vertikal) ] ", vert_style),
        Span::styled(
            "  (Umschalten mit [Space/1/2])",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let layout_block = Block::default()
        .title(" 📐 Ansichts-Layout ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(layout_border_color));
    let layout_p = Paragraph::new(layout_line).block(layout_block);
    frame.render_widget(layout_p, chunks[1]);

    // 3. Body: Two columns (Left: Status List, Right: Instructions & Help)
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[2]);

    // Status List
    let is_list_focused = state.focus == SettingsFocus::StatusList;
    let list_border_color = if is_list_focused {
        Color::Yellow
    } else {
        Color::DarkGray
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
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let mut spans = vec![
                Span::styled(prefix, Style::default().fg(Color::Yellow)),
                Span::styled(format!("{}. ", i + 1), Style::default().fg(Color::DarkGray)),
                Span::styled(status_name, name_style),
            ];

            if is_completed {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    "[✓ Abschluss-Status]",
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list_block = Block::default()
        .title(" Status-Pipeline (Reihenfolge des Workflows) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(list_border_color));

    let list = List::new(items).block(list_block);
    frame.render_widget(list, body_chunks[0]);

    // Instructions Box
    let help_block = Block::default()
        .title(" Aktionen & Anleitung ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::White));

    let help_text = vec![
        Line::from(Span::styled(
            "Status verwalten:",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(
                " [a] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Neuen Status anlegen"),
        ]),
        Line::from(vec![
            Span::styled(
                " [e] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Ausgewählten Status umbenennen"),
        ]),
        Line::from(vec![
            Span::styled(
                " [d] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Ausgewählten Status entfernen"),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Reihenfolge & Abschluss:",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled(
                " [K] / [Shift+↑] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("In Pipeline nach oben verschieben"),
        ]),
        Line::from(vec![
            Span::styled(
                " [J] / [Shift+↓] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("In Pipeline nach unten verschieben"),
        ]),
        Line::from(vec![
            Span::styled(
                " [Space] ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Als Abschluss-Status [✓] festlegen"),
        ]),
    ];

    let help_p = Paragraph::new(help_text).block(help_block);
    frame.render_widget(help_p, body_chunks[1]);

    // 4. Buttons Row
    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[3]);

    let save_style = if state.focus == SettingsFocus::SaveButton {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Green)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    };

    let save_btn = Paragraph::new(Line::from(" [ Speichern & Übernehmen ] "))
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
            .bg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };

    let back_btn = Paragraph::new(Line::from(" [ Zurück / Abbrechen ] "))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(back_style),
        );
    frame.render_widget(back_btn, btn_chunks[1]);

    // 5. Dedicated Footer / Shortcuts
    let footer_block = Block::default()
        .title(" ⌨️ Befehle & Shortcuts ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));

    let footer_line = if let Some(msg) = &state.status_message {
        Line::from(vec![
            Span::styled(" ℹ️  ", Style::default().fg(Color::Cyan)),
            Span::styled(
                msg,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled(
                "[Tab] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Fokus wechseln  "),
            Span::styled(
                "[Space] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Umschalten / Auswählen  "),
            Span::styled(
                "[Enter] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Speichern  "),
            Span::styled(
                "[Esc/q/c] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Zurück zur Aufgabenliste"),
        ])
    };

    let footer_p = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer_p, chunks[4]);

    // 6. Floating Sub-Dialog (if active)
    if let Some(dialog) = &state.editing_dialog {
        render_sub_dialog(dialog, frame);
    }
}

fn render_sub_dialog(dialog: &StatusDialogState, frame: &mut Frame) {
    let area = frame.area();
    let width = 50.min(area.width.saturating_sub(4));
    let height = 9.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    let popup_area = Rect::new(x, y, width, height);

    frame.render_widget(Clear, popup_area);

    let title = if dialog.is_new {
        " Neuer Status "
    } else {
        " Status umbenennen "
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Cyan));

    frame.render_widget(block, popup_area);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Input
            Constraint::Length(1), // Hint or Error
        ])
        .split(popup_area);

    let input_block = Block::default()
        .title(" Name ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Yellow));

    let text = format!("{}▏", dialog.input);
    let p = Paragraph::new(text).block(input_block);
    frame.render_widget(p, inner[0]);

    if let Some(err) = &dialog.error_message {
        let err_p = Paragraph::new(Line::from(Span::styled(
            err,
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
        frame.render_widget(err_p, inner[1]);
    } else {
        let hint_p = Paragraph::new(Line::from(vec![
            Span::styled("[Enter]", Style::default().fg(Color::Cyan)),
            Span::styled(" Bestätigen  ", Style::default().fg(Color::DarkGray)),
            Span::styled("[Esc]", Style::default().fg(Color::Cyan)),
            Span::styled(" Abbrechen", Style::default().fg(Color::DarkGray)),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(hint_p, inner[1]);
    }
}
