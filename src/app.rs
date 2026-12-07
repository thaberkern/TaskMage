use crate::config::{Config, PathResolution, init_tasks_file, resolve_tasks_path};
use crate::domain::Document;
use crate::storage::{parse, serialize};
use crate::ui::onboarding::{self, OnboardingFocus, OnboardingState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum AppView {
    Onboarding(OnboardingState),
    TaskList,
}

pub struct App {
    pub view: AppView,
    pub working_dir: PathBuf,
    pub tasks_file: Option<PathBuf>,
    pub document: Document,
    pub selected_task_index: usize,
    pub status_message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(cli_file: Option<&str>, working_dir: PathBuf) -> io::Result<Self> {
        match resolve_tasks_path(cli_file, &working_dir)? {
            PathResolution::Resolved(path) => {
                let _ = init_tasks_file(&path)?;
                let content = fs::read_to_string(&path)?;
                let document = parse(&content);
                Ok(Self {
                    view: AppView::TaskList,
                    working_dir,
                    tasks_file: Some(path),
                    document,
                    selected_task_index: 0,
                    status_message: Some("Aufgaben geladen.".to_string()),
                    should_quit: false,
                })
            }
            PathResolution::NeedsOnboarding => Ok(Self {
                view: AppView::Onboarding(OnboardingState::new()),
                working_dir,
                tasks_file: None,
                document: Document::new(),
                selected_task_index: 0,
                status_message: None,
                should_quit: false,
            }),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> io::Result<()> {
        match &mut self.view {
            AppView::Onboarding(_) => self.handle_onboarding_key(key),
            AppView::TaskList => self.handle_task_list_key(key),
        }
    }

    fn handle_onboarding_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let state = match &mut self.view {
            AppView::Onboarding(s) => s,
            _ => return Ok(()),
        };

        match key.code {
            KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Tab => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    state.prev_focus();
                } else {
                    state.next_focus();
                }
            }
            KeyCode::BackTab => {
                state.prev_focus();
            }
            KeyCode::Enter => match state.focus {
                OnboardingFocus::Input | OnboardingFocus::SaveButton => {
                    self.confirm_onboarding()?;
                }
                OnboardingFocus::CancelButton => {
                    self.should_quit = true;
                }
            },
            KeyCode::Char(c) => match state.focus {
                OnboardingFocus::Input => {
                    state.input.push(c);
                    state.error_message = None;
                }
                OnboardingFocus::SaveButton => {
                    if c == ' ' {
                        self.confirm_onboarding()?;
                    }
                }
                OnboardingFocus::CancelButton => {
                    if c == ' ' {
                        self.should_quit = true;
                    }
                }
            },
            KeyCode::Backspace if state.focus == OnboardingFocus::Input => {
                state.input.pop();
                state.error_message = None;
            }
            _ => {}
        }

        Ok(())
    }

    fn confirm_onboarding(&mut self) -> io::Result<()> {
        let input_path = match &self.view {
            AppView::Onboarding(s) => s.input.trim().to_string(),
            _ => return Ok(()),
        };

        if input_path.is_empty() {
            if let AppView::Onboarding(ref mut s) = self.view {
                s.error_message = Some("Bitte gib einen Dateinamen an!".to_string());
            }
            return Ok(());
        }

        let target_path = if Path::new(&input_path).is_absolute() {
            PathBuf::from(&input_path)
        } else {
            self.working_dir.join(&input_path)
        };

        init_tasks_file(&target_path)?;
        let config = Config::new(&input_path);
        config.save_to_dir(&self.working_dir)?;

        let content = fs::read_to_string(&target_path)?;
        self.document = parse(&content);
        self.tasks_file = Some(target_path);
        self.selected_task_index = 0;
        self.status_message = Some("Datei initialisiert und geladen.".to_string());
        self.view = AppView::TaskList;

        Ok(())
    }

    fn handle_task_list_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let task_count = self.document.tasks().len();

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected_task_index > 0 {
                    self.selected_task_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if task_count > 0 && self.selected_task_index < task_count - 1 {
                    self.selected_task_index += 1;
                }
            }
            KeyCode::Char(' ') => {
                let tasks = self.document.tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let task_id = task.id.clone();
                    self.document.toggle_task(&task_id);
                    self.save_document()?;
                    self.status_message = Some("Task-Status aktualisiert.".to_string());
                }
            }
            _ => {}
        }

        Ok(())
    }

    pub fn save_document(&mut self) -> io::Result<()> {
        if let Some(path) = &self.tasks_file {
            let serialized = serialize(&self.document);
            fs::write(path, serialized)?;
        }
        Ok(())
    }

    pub fn render(&self, frame: &mut Frame) {
        match &self.view {
            AppView::Onboarding(state) => {
                onboarding::render(state, frame);
            }
            AppView::TaskList => {
                self.render_task_list(frame);
            }
        }
    }

    fn render_task_list(&self, frame: &mut Frame) {
        let area = frame.area();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(5),    // Main content
                Constraint::Length(1), // Status bar
            ])
            .split(area);

        // 1. Header
        let file_display = self
            .tasks_file
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Keine Datei".to_string());

        let header = Paragraph::new(Line::from(vec![
            Span::styled(
                " 🔮 TaskMage ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("• ", Style::default().fg(Color::DarkGray)),
            Span::styled(&file_display, Style::default().fg(Color::Yellow)),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(header, chunks[0]);

        // 2. Task list
        let tasks = self.document.tasks();
        let items: Vec<ListItem> = tasks
            .iter()
            .enumerate()
            .map(|(i, task)| {
                let is_selected = i == self.selected_task_index;
                let check = if task.status.is_done() {
                    "[✓]"
                } else {
                    "[ ]"
                };
                let check_style = if task.status.is_done() {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::White)
                };

                let title_style = if is_selected {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else if task.status.is_done() {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default().fg(Color::White)
                };

                let mut spans = vec![
                    Span::styled(format!(" {check} "), check_style),
                    Span::styled(&task.title, title_style),
                ];

                for tag in &task.tags {
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        format!("#{tag}"),
                        Style::default().fg(Color::Magenta),
                    ));
                }

                if let Some(tag) = task.priority.as_tag() {
                    let color = match task.priority {
                        crate::domain::Priority::High => Color::Red,
                        crate::domain::Priority::Medium => Color::Yellow,
                        crate::domain::Priority::Low => Color::Blue,
                        crate::domain::Priority::None => Color::DarkGray,
                    };
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        tag,
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ));
                }

                let prefix = if is_selected { "▶" } else { " " };
                let item_line = Line::from(
                    std::iter::once(Span::styled(
                        format!("{prefix} "),
                        Style::default().fg(Color::Yellow),
                    ))
                    .chain(spans)
                    .collect::<Vec<_>>(),
                );

                ListItem::new(item_line)
            })
            .collect();

        let list_block = Block::default()
            .title(format!(" Aufgaben ({}) ", tasks.len()))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::White));

        let list = List::new(items).block(list_block);
        frame.render_widget(list, chunks[1]);

        // 3. Status bar
        let status_text = self
            .status_message
            .as_deref()
            .unwrap_or("[↑/↓/j/k] Navigieren | [Space] Abhaken | [q] Beenden");

        let status = Paragraph::new(Line::from(vec![
            Span::styled(" ", Style::default()),
            Span::styled(status_text, Style::default().fg(Color::DarkGray)),
        ]))
        .alignment(Alignment::Left);
        frame.render_widget(status, chunks[2]);
    }
}
