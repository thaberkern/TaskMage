use crate::config::ListLayout;
use crate::i18n::{LanguageChoice, Messages};
use crate::ui::theme::{DarkTheme, LightTheme, Theme, ThemeMode};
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
    HideCompletedToggle,
    ThemeToggle,
    LanguageToggle,
    ServerToggle,
    StatusList,
    SaveButton,
    BackButton,
}

#[derive(Debug, Clone)]
pub struct PortDialogState {
    pub input: String,
    pub error_message: Option<String>,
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
    pub dark_theme: DarkTheme,
    pub light_theme: LightTheme,
    pub language: LanguageChoice,
    pub hide_completed: bool,
    pub statuses: Vec<String>,
    pub completed_status: String,
    pub server_enabled: bool,
    pub server_port: u16,
    pub selected_index: usize,
    pub focus: SettingsFocus,
    pub editing_dialog: Option<StatusDialogState>,
    pub port_dialog: Option<PortDialogState>,
    pub status_message: Option<String>,
}

impl SettingsState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: ListLayout,
        theme: ThemeMode,
        dark_theme: DarkTheme,
        light_theme: LightTheme,
        language: LanguageChoice,
        hide_completed: bool,
        statuses: Vec<String>,
        completed_status: String,
        server_enabled: bool,
        server_port: u16,
    ) -> Self {
        Self {
            layout,
            theme,
            dark_theme,
            light_theme,
            language,
            hide_completed,
            statuses,
            completed_status,
            server_enabled,
            server_port,
            selected_index: 0,
            focus: SettingsFocus::LayoutToggle,
            editing_dialog: None,
            port_dialog: None,
            status_message: None,
        }
    }

    pub fn current_theme(&self) -> Theme {
        match self.theme {
            ThemeMode::Dark => self.dark_theme.to_theme(),
            ThemeMode::Light => self.light_theme.to_theme(),
        }
    }

    pub fn toggle_layout(&mut self) {
        self.layout = self.layout.toggle();
        self.status_message = Some(format!("Layout: {}", self.layout.label()));
    }

    pub fn toggle_hide_completed(&mut self) {
        self.hide_completed = !self.hide_completed;
        self.status_message = Some(if self.hide_completed {
            "Erledigte Aufgaben: Ausgeblendet".to_string()
        } else {
            "Erledigte Aufgaben: Angezeigt".to_string()
        });
    }

    pub fn toggle_theme_mode(&mut self) {
        self.theme = self.theme.toggle();
        self.status_message = Some(format!("Mode: {}", self.theme.label()));
    }

    pub fn cycle_theme_variant(&mut self, forward: bool) {
        match self.theme {
            ThemeMode::Dark => {
                self.dark_theme = if forward {
                    self.dark_theme.next()
                } else {
                    self.dark_theme.prev()
                };
                self.status_message = Some(format!("Dark Theme: {}", self.dark_theme.label()));
            }
            ThemeMode::Light => {
                self.light_theme = if forward {
                    self.light_theme.next()
                } else {
                    self.light_theme.prev()
                };
                self.status_message = Some(format!("Light Theme: {}", self.light_theme.label()));
            }
        }
    }

    pub fn set_theme_variant_index(&mut self, idx: usize) {
        match self.theme {
            ThemeMode::Dark => {
                if let Some(t) = DarkTheme::ALL.get(idx) {
                    self.dark_theme = *t;
                    self.status_message = Some(format!("Dark Theme: {}", self.dark_theme.label()));
                }
            }
            ThemeMode::Light => {
                if let Some(t) = LightTheme::ALL.get(idx) {
                    self.light_theme = *t;
                    self.status_message =
                        Some(format!("Light Theme: {}", self.light_theme.label()));
                }
            }
        }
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

        if self.selected_index >= self.statuses.len() {
            self.selected_index = self.statuses.len().saturating_sub(1);
        }

        self.status_message = Some(format!("Status '{removed}' deleted."));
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

    pub fn cancel_dialog(&mut self) {
        self.editing_dialog = None;
    }

    pub fn confirm_dialog(&mut self, messages: &Messages) -> bool {
        let (is_new, input) = match &self.editing_dialog {
            Some(d) => (d.is_new, d.input.trim().to_string()),
            None => return false,
        };

        if input.is_empty() {
            if let Some(dialog) = &mut self.editing_dialog {
                dialog.error_message = Some(messages.settings_err_empty().to_string());
            }
            return false;
        }

        let exists = self.statuses.iter().enumerate().any(|(idx, s)| {
            s.eq_ignore_ascii_case(&input) && (is_new || idx != self.selected_index)
        });

        if exists {
            if let Some(dialog) = &mut self.editing_dialog {
                dialog.error_message = Some(messages.settings_err_exists().to_string());
            }
            return false;
        }

        if is_new {
            self.statuses.push(input.clone());
            self.selected_index = self.statuses.len() - 1;
            self.status_message = Some(format!("Status '{input}' added."));
        } else {
            let old_name = self.statuses[self.selected_index].clone();
            self.statuses[self.selected_index] = input.clone();
            if self.completed_status == old_name {
                self.completed_status = input.clone();
            }
            self.status_message = Some(format!("Status updated to '{input}'."));
        }

        self.editing_dialog = None;
        true
    }

    pub fn toggle_server(&mut self) {
        self.server_enabled = !self.server_enabled;
        self.status_message = Some(if self.server_enabled {
            format!("Web Server: Enabled (Port {})", self.server_port)
        } else {
            "Web Server: Disabled".to_string()
        });
    }

    pub fn open_port_dialog(&mut self) {
        self.port_dialog = Some(PortDialogState {
            input: self.server_port.to_string(),
            error_message: None,
        });
    }

    pub fn confirm_port_dialog(&mut self, messages: &Messages) -> bool {
        let input = match &self.port_dialog {
            Some(d) => d.input.trim().to_string(),
            None => return false,
        };

        match input.parse::<u16>() {
            Ok(p) if p > 0 => {
                self.server_port = p;
                self.status_message = Some(format!("Web Server Port: {p}"));
                self.port_dialog = None;
                true
            }
            _ => {
                if let Some(dialog) = &mut self.port_dialog {
                    dialog.error_message = Some(messages.settings_err_port_invalid().to_string());
                }
                false
            }
        }
    }
}

pub fn render(
    state: &SettingsState,
    messages: &Messages,
    external_theme: &Theme,
    frame: &mut Frame,
) {
    let area = frame.area();
    // Live theme preview: render settings with the active theme configuration
    let live_theme = state.current_theme();
    let theme = &live_theme;
    let _ = external_theme;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Layout Setting
            Constraint::Length(3), // Hide Completed Setting
            Constraint::Length(4), // Theme Setting (Mode + Palette)
            Constraint::Length(3), // Language Setting
            Constraint::Length(3), // Web Server Setting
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

    // 3. Hide Completed Setting
    let is_hide_focused = state.focus == SettingsFocus::HideCompletedToggle;
    let hide_border = if is_hide_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let show_all_style = if !state.hide_completed {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let hide_done_style = if state.hide_completed {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let hide_line = Line::from(vec![
        Span::styled(
            messages.settings_hide_completed_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(messages.settings_hide_completed_show(), show_all_style),
        Span::raw("   "),
        Span::styled(messages.settings_hide_completed_hide(), hide_done_style),
        Span::styled(
            messages.settings_layout_hint(),
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let hide_block = Block::default()
        .title(messages.settings_hide_completed_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(hide_border));
    let hide_p = Paragraph::new(hide_line).block(hide_block);
    frame.render_widget(hide_p, chunks[2]);

    // 4. Theme Setting (Mode + Palette)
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

    let theme_line1 = Line::from(vec![
        Span::styled(
            messages.settings_theme_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(messages.settings_theme_dark(), dark_style),
        Span::raw("   "),
        Span::styled(messages.settings_theme_light(), light_style),
        Span::styled(
            " [Space / m: Modus] ",
            Style::default().fg(theme.text_muted),
        ),
    ]);

    // Palette selection line
    let mut palette_spans = vec![Span::styled(
        messages.settings_theme_variant_label(),
        Style::default().fg(theme.text),
    )];

    match state.theme {
        ThemeMode::Dark => {
            for (i, dt) in DarkTheme::ALL.iter().enumerate() {
                let is_active = state.dark_theme == *dt;
                let num = i + 1;
                let style = if is_active {
                    Style::default()
                        .fg(Color::Black)
                        .bg(theme.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text_muted)
                };
                if i > 0 {
                    palette_spans.push(Span::raw(" "));
                }
                palette_spans.push(Span::styled(format!(" [{num}: {}] ", dt.label()), style));
            }
        }
        ThemeMode::Light => {
            for (i, lt) in LightTheme::ALL.iter().enumerate() {
                let is_active = state.light_theme == *lt;
                let num = i + 1;
                let style = if is_active {
                    Style::default()
                        .fg(Color::Black)
                        .bg(theme.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text_muted)
                };
                if i > 0 {
                    palette_spans.push(Span::raw(" "));
                }
                palette_spans.push(Span::styled(format!(" [{num}: {}] ", lt.label()), style));
            }
        }
    }
    palette_spans.push(Span::styled(
        " [1-5 / ←/→] ",
        Style::default().fg(theme.text_muted),
    ));

    let theme_line2 = Line::from(palette_spans);

    let theme_block = Block::default()
        .title(messages.settings_theme_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme_border));
    let theme_p = Paragraph::new(vec![theme_line1, theme_line2]).block(theme_block);
    frame.render_widget(theme_p, chunks[3]);

    // 5. Language Setting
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
            messages.settings_layout_hint(),
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let lang_block = Block::default()
        .title(messages.settings_lang_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(lang_border));
    let lang_p = Paragraph::new(lang_line).block(lang_block);
    frame.render_widget(lang_p, chunks[4]);

    // 6. Web Server Setting
    let is_server_focused = state.focus == SettingsFocus::ServerToggle;
    let server_border = if is_server_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let server_off_style = if !state.server_enabled {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let server_on_style = if state.server_enabled {
        Style::default()
            .fg(Color::Black)
            .bg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_muted)
    };

    let server_line = Line::from(vec![
        Span::styled(
            messages.settings_server_label(),
            Style::default().fg(theme.text),
        ),
        Span::styled(messages.settings_server_disabled(), server_off_style),
        Span::raw("   "),
        Span::styled(messages.settings_server_enabled(), server_on_style),
        Span::raw("   "),
        Span::styled(
            messages.settings_server_port_btn(state.server_port),
            if is_server_focused {
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text_muted)
            },
        ),
        Span::styled(
            messages.settings_layout_hint(),
            Style::default().fg(theme.text_muted),
        ),
    ]);

    let server_block = Block::default()
        .title(messages.settings_server_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(server_border));
    let server_p = Paragraph::new(server_line).block(server_block);
    frame.render_widget(server_p, chunks[5]);

    // 7. Workflow Status Pipeline & Help (Split into List and Sidebar)
    let is_status_focused = state.focus == SettingsFocus::StatusList;
    let status_border = if is_status_focused {
        theme.border_focused
    } else {
        theme.border
    };

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(chunks[6]);

    let list_items: Vec<ListItem> = state
        .statuses
        .iter()
        .enumerate()
        .map(|(i, status_name)| {
            let is_selected = is_status_focused && i == state.selected_index;
            let is_completed = status_name == &state.completed_status;

            let prefix = if is_selected { "▶ " } else { "  " };
            let (badge_style, badge_text) = if is_completed {
                (
                    Style::default()
                        .fg(theme.success)
                        .add_modifier(Modifier::BOLD),
                    messages.settings_completed_badge().to_string(),
                )
            } else {
                (
                    Style::default().fg(theme.status_color(status_name)),
                    format!("{}. ", i + 1),
                )
            };

            let name_style = if is_selected {
                match theme.mode {
                    ThemeMode::Dark => Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                    ThemeMode::Light => Style::default()
                        .fg(Color::Black)
                        .bg(Color::Rgb(254, 225, 125))
                        .add_modifier(Modifier::BOLD),
                }
            } else {
                Style::default().fg(theme.text)
            };

            let line = Line::from(vec![
                Span::styled(prefix, Style::default().fg(theme.accent)),
                Span::styled(badge_text, badge_style),
                Span::raw(" "),
                Span::styled(status_name, name_style),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list_block = Block::default()
        .title(messages.settings_pipeline_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(status_border));

    let list = List::new(list_items).block(list_block);
    frame.render_widget(list, body_chunks[0]);

    // Help Sidebar
    let help_lines = vec![
        Line::from(vec![Span::styled(
            messages.settings_help_title(),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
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

    let help_block = Block::default()
        .title(messages.settings_help_title())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let help_p = Paragraph::new(help_lines).block(help_block);
    frame.render_widget(help_p, body_chunks[1]);

    // 8. Action Buttons (Save & Back)
    let btn_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[7]);

    let is_save_focused = state.focus == SettingsFocus::SaveButton;
    let save_border = if is_save_focused {
        theme.border_focused
    } else {
        theme.border
    };
    let save_style = if is_save_focused {
        Style::default()
            .fg(Color::Black)
            .bg(theme.accent)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text).add_modifier(Modifier::BOLD)
    };

    let save_btn = Paragraph::new(Line::from(vec![Span::styled(
        messages.settings_btn_save(),
        save_style,
    )]))
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(save_border)),
    );
    frame.render_widget(save_btn, btn_chunks[0]);

    let is_back_focused = state.focus == SettingsFocus::BackButton;
    let back_border = if is_back_focused {
        theme.border_focused
    } else {
        theme.border
    };
    let back_style = if is_back_focused {
        Style::default()
            .fg(Color::Black)
            .bg(theme.text)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text)
    };

    let back_btn = Paragraph::new(Line::from(vec![Span::styled(
        messages.settings_btn_back(),
        back_style,
    )]))
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(back_border)),
    );
    frame.render_widget(back_btn, btn_chunks[1]);

    // 9. Dedicated Footer
    let footer_block = Block::default()
        .title(" ⌨️ Navigation ")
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
                "[p/e] ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Port  ", Style::default().fg(theme.text)),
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

    let footer = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer, chunks[8]);

    // Render Sub-dialogs if open
    if let Some(dialog) = &state.editing_dialog {
        render_status_dialog(dialog, messages, theme, frame, area);
    }
    if let Some(dialog) = &state.port_dialog {
        render_port_dialog(dialog, messages, theme, frame, area);
    }
}

fn render_port_dialog(
    dialog: &PortDialogState,
    messages: &Messages,
    theme: &Theme,
    frame: &mut Frame,
    area: Rect,
) {
    let popup_width = 46.min(area.width.saturating_sub(4));
    let popup_height = 9.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let title = messages.settings_dialog_port_title();

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            title,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.accent));

    frame.render_widget(block, popup_area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1), // Prompt
            Constraint::Length(3), // Input field
            Constraint::Length(1), // Error or Hint
        ])
        .split(popup_area);

    let prompt = Paragraph::new(title).style(Style::default().fg(theme.text));
    frame.render_widget(prompt, inner_chunks[0]);

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    let input_line = Line::from(vec![
        Span::raw(" "),
        Span::styled(
            &dialog.input,
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        ),
        Span::styled("█", Style::default().fg(theme.primary)),
    ]);
    let input_p = Paragraph::new(input_line).block(input_block);
    frame.render_widget(input_p, inner_chunks[1]);

    if let Some(err) = &dialog.error_message {
        let err_p = Paragraph::new(Line::from(vec![Span::styled(
            err,
            Style::default().fg(theme.error),
        )]));
        frame.render_widget(err_p, inner_chunks[2]);
    } else {
        let hint_p = Paragraph::new(Line::from(vec![Span::styled(
            " [Enter] Übernehmen   [Esc] Abbrechen ",
            Style::default().fg(theme.text_muted),
        )]));
        frame.render_widget(hint_p, inner_chunks[2]);
    }
}

fn render_status_dialog(
    dialog: &StatusDialogState,
    messages: &Messages,
    theme: &Theme,
    frame: &mut Frame,
    area: Rect,
) {
    let popup_width = 50.min(area.width.saturating_sub(4));
    let popup_height = 9.min(area.height.saturating_sub(2));

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    frame.render_widget(Clear, popup_area);

    let title = if dialog.is_new {
        messages.settings_dialog_add_title()
    } else {
        messages.settings_dialog_edit_title()
    };

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            title,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.accent));

    frame.render_widget(block, popup_area);

    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1), // Prompt
            Constraint::Length(3), // Input field
            Constraint::Length(1), // Error or Hint
        ])
        .split(popup_area);

    let prompt = Paragraph::new(title).style(Style::default().fg(theme.text));
    frame.render_widget(prompt, inner_chunks[0]);

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    let input_p = Paragraph::new(format!("{}█", dialog.input))
        .style(Style::default().fg(theme.text).add_modifier(Modifier::BOLD))
        .block(input_block);
    frame.render_widget(input_p, inner_chunks[1]);

    let hint_line = if let Some(err) = &dialog.error_message {
        Line::from(vec![
            Span::styled(" ⚠️  ", Style::default().fg(theme.error)),
            Span::styled(
                err,
                Style::default()
                    .fg(theme.error)
                    .add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("[Enter]", Style::default().fg(theme.primary)),
            Span::styled(" Confirm  ", Style::default().fg(theme.text_muted)),
            Span::styled("[Esc]", Style::default().fg(theme.primary)),
            Span::styled(" Cancel", Style::default().fg(theme.text_muted)),
        ])
    };

    let hint_p = Paragraph::new(hint_line).alignment(Alignment::Center);
    frame.render_widget(hint_p, inner_chunks[2]);
}
