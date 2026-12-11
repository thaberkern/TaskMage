use crate::config::{
    Config, ListLayout, PathResolution, init_tasks_file, init_tasks_file_with_lang,
    resolve_tasks_path,
};
use crate::domain::{Document, Task, TaskStatus};
use crate::i18n::{LanguageChoice, Messages};
use crate::storage::{parse, serialize};
use crate::ui::confirm_modal::{self, ConfirmAction, ConfirmFocus, ConfirmModalState};
use crate::ui::kanban::render_kanban_board;
use crate::ui::onboarding::{self, OnboardingFocus, OnboardingState};
use crate::ui::settings::{self, SettingsFocus, SettingsState};
use crate::ui::task_list::render_main_view;
use crate::ui::task_modal::{self, TaskFormFocus, TaskFormState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MainTab {
    #[default]
    List,
    Kanban,
}

#[derive(Debug)]
pub enum AppView {
    Onboarding(OnboardingState),
    TaskList,
    TaskModal(TaskFormState),
    ConfirmDelete(ConfirmModalState),
    Settings(SettingsState),
}

pub struct App {
    pub view: AppView,
    pub active_tab: MainTab,
    pub kanban_col_index: usize,
    pub kanban_row_index: usize,
    pub working_dir: PathBuf,
    pub tasks_file: Option<PathBuf>,
    pub config: Config,
    pub document: Document,
    pub selected_task_index: usize,
    pub status_message: Option<String>,
    pub should_quit: bool,
    pub last_file_modified: Option<SystemTime>,
    pub last_mtime_check: Instant,
    pub web_server: Option<crate::web::WebServerHandle>,
}

impl App {
    pub fn new(cli_file: Option<&str>, working_dir: PathBuf) -> io::Result<Self> {
        let loaded_config = Config::load_from_dir(&working_dir)?.unwrap_or_default();
        let messages = Messages::new(loaded_config.language.resolve());

        match resolve_tasks_path(cli_file, &working_dir)? {
            PathResolution::Resolved(path) => {
                let _ = init_tasks_file(&path)?;
                let content = fs::read_to_string(&path)?;
                let mut document = parse(&content);
                let ids_assigned = document.ensure_unique_ids();
                if ids_assigned {
                    let serialized = serialize(&document);
                    let _ = fs::write(&path, serialized);
                }
                let last_file_modified = fs::metadata(&path).and_then(|m| m.modified()).ok();
                let web_server = if loaded_config.server_enabled {
                    crate::web::start_web_server(
                        working_dir.clone(),
                        Some(path.to_string_lossy().to_string()),
                        loaded_config.server_port,
                    )
                    .ok()
                } else {
                    None
                };
                Ok(Self {
                    view: AppView::TaskList,
                    active_tab: MainTab::List,
                    kanban_col_index: 0,
                    kanban_row_index: 0,
                    working_dir,
                    tasks_file: Some(path),
                    config: loaded_config,
                    document,
                    selected_task_index: 0,
                    status_message: Some(messages.msg_loaded().to_string()),
                    should_quit: false,
                    last_file_modified,
                    last_mtime_check: Instant::now(),
                    web_server,
                })
            }
            PathResolution::NeedsOnboarding => Ok(Self {
                view: AppView::Onboarding(OnboardingState::new()),
                active_tab: MainTab::List,
                kanban_col_index: 0,
                kanban_row_index: 0,
                working_dir,
                tasks_file: None,
                config: loaded_config,
                document: Document::new(),
                selected_task_index: 0,
                status_message: None,
                should_quit: false,
                last_file_modified: None,
                last_mtime_check: Instant::now(),
                web_server: None,
            }),
        }
    }

    pub fn web_server_port(&self) -> Option<u16> {
        self.web_server.as_ref().map(|s| s.port())
    }

    pub fn messages(&self) -> Messages {
        Messages::new(self.config.language.resolve())
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> io::Result<()> {
        match &mut self.view {
            AppView::Onboarding(_) => self.handle_onboarding_key(key),
            AppView::TaskList => match self.active_tab {
                MainTab::List => self.handle_task_list_key(key),
                MainTab::Kanban => self.handle_kanban_key(key),
            },
            AppView::TaskModal(_) => self.handle_task_modal_key(key),
            AppView::ConfirmDelete(_) => self.handle_confirm_delete_key(key),
            AppView::Settings(_) => self.handle_settings_key(key),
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
            let err_msg = self.messages().onboarding_err_empty().to_string();
            if let AppView::Onboarding(ref mut s) = self.view {
                s.error_message = Some(err_msg);
            }
            return Ok(());
        }

        let target_path = if Path::new(&input_path).is_absolute() {
            PathBuf::from(&input_path)
        } else {
            self.working_dir.join(&input_path)
        };

        let lang = self.config.language.resolve();
        init_tasks_file_with_lang(&target_path, lang)?;
        let mut config = Config::new(&input_path).with_language(self.config.language);
        config.statuses = crate::config::default_statuses_for_lang(lang);
        config.completed_status = crate::config::default_completed_status_for_lang(lang);
        config.save_to_dir(&self.working_dir)?;
        self.config = config;

        let content = fs::read_to_string(&target_path)?;
        let mut document = parse(&content);
        let ids_assigned = document.ensure_unique_ids();
        if ids_assigned {
            let serialized = serialize(&document);
            let _ = fs::write(&target_path, serialized);
        }
        self.last_file_modified = fs::metadata(&target_path).and_then(|m| m.modified()).ok();
        self.last_mtime_check = Instant::now();
        self.document = document;
        self.tasks_file = Some(target_path);
        self.selected_task_index = 0;
        self.status_message = Some(self.messages().msg_initialized().to_string());
        self.view = AppView::TaskList;

        Ok(())
    }

    pub fn visible_tasks(&self) -> Vec<&Task> {
        let sorted = self.document.sorted_tasks();
        if self.config.hide_completed {
            sorted.into_iter().filter(|t| !t.completed).collect()
        } else {
            sorted
        }
    }

    fn handle_task_list_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let task_count = self.visible_tasks().len();
        if self.selected_task_index >= task_count && task_count > 0 {
            self.selected_task_index = task_count - 1;
        } else if task_count == 0 {
            self.selected_task_index = 0;
        }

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
            KeyCode::Char('x') => {
                self.config.hide_completed = !self.config.hide_completed;
                self.config.save_to_dir(&self.working_dir)?;
                let count = self.visible_tasks().len();
                if self.selected_task_index >= count && count > 0 {
                    self.selected_task_index = count - 1;
                }
                self.status_message = Some(
                    self.messages()
                        .msg_hide_completed_toggled(self.config.hide_completed)
                        .to_string(),
                );
            }
            KeyCode::Char('r') | KeyCode::F(5) => {
                self.reload_from_file(true)?;
            }
            KeyCode::Char('D') => {
                let completed_count = self.document.tasks().iter().filter(|t| t.completed).count();
                if completed_count == 0 {
                    self.status_message =
                        Some(self.messages().msg_no_completed_to_purge().to_string());
                } else {
                    self.view =
                        AppView::ConfirmDelete(ConfirmModalState::new_purge(completed_count));
                }
            }
            KeyCode::Char('a') => {
                let modal = TaskFormState::for_new_task(self.config.statuses.clone());
                self.view = AppView::TaskModal(modal);
            }
            KeyCode::Char('e') => {
                let tasks = self.visible_tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let modal = TaskFormState::for_edit_task(task, self.config.statuses.clone());
                    self.view = AppView::TaskModal(modal);
                }
            }
            KeyCode::Delete | KeyCode::Char('d') => {
                let tasks = self.visible_tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let modal = ConfirmModalState::new(task.id.clone(), task.title.clone());
                    self.view = AppView::ConfirmDelete(modal);
                }
            }
            KeyCode::Char(' ') => {
                let tasks = self.visible_tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let task_id = task.id.clone();
                    self.document.toggle_task(&task_id);
                    self.save_document()?;
                    let updated_tasks = self.visible_tasks();
                    if let Some(new_idx) = updated_tasks.iter().position(|t| t.id == task_id) {
                        self.selected_task_index = new_idx;
                    } else if self.selected_task_index >= updated_tasks.len()
                        && !updated_tasks.is_empty()
                    {
                        self.selected_task_index = updated_tasks.len() - 1;
                    }
                    self.status_message = Some(self.messages().msg_task_toggled().to_string());
                }
            }
            KeyCode::Char('s') => {
                let tasks = self.visible_tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let task_id = task.id.clone();
                    if let Some(task_mut) = self.document.find_task_mut(&task_id) {
                        task_mut.cycle_status(&self.config.statuses);
                        let new_status = task_mut.status.to_string();
                        self.save_document()?;
                        let updated_tasks = self.visible_tasks();
                        if let Some(new_idx) = updated_tasks.iter().position(|t| t.id == task_id) {
                            self.selected_task_index = new_idx;
                        }
                        self.status_message = Some(self.messages().msg_status_changed(&new_status));
                    }
                }
            }
            KeyCode::Char('1') => {
                self.active_tab = MainTab::List;
            }
            KeyCode::Char('2') => {
                self.active_tab = MainTab::Kanban;
                let target = self
                    .visible_tasks()
                    .get(self.selected_task_index)
                    .map(|t| (t.id.clone(), t.status.as_str().to_string()));
                if let Some((task_id, status_str)) = target {
                    let col = self
                        .config
                        .statuses
                        .iter()
                        .position(|s| s.eq_ignore_ascii_case(&status_str))
                        .unwrap_or(0);
                    self.kanban_col_index = col;
                    let col_tasks = self.get_kanban_tasks(col);
                    self.kanban_row_index =
                        col_tasks.iter().position(|t| t.id == task_id).unwrap_or(0);
                } else {
                    self.kanban_row_index = 0;
                }
            }
            KeyCode::Char('c') | KeyCode::Char('o') => {
                let settings = SettingsState::new(
                    self.config.layout,
                    self.config.theme,
                    self.config.dark_theme,
                    self.config.light_theme,
                    self.config.language,
                    self.config.hide_completed,
                    self.config.statuses.clone(),
                    self.config.completed_status.clone(),
                    self.config.server_enabled,
                    self.config.server_port,
                );
                self.view = AppView::Settings(settings);
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_task_modal_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let state = match &mut self.view {
            AppView::TaskModal(s) => s,
            _ => return Ok(()),
        };

        match key.code {
            KeyCode::Esc => {
                self.view = AppView::TaskList;
            }
            KeyCode::Tab => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    state.focus = state.focus.prev();
                } else {
                    state.focus = state.focus.next();
                }
            }
            KeyCode::BackTab => {
                state.focus = state.focus.prev();
            }
            KeyCode::Enter => match state.focus {
                TaskFormFocus::SaveButton => {
                    self.save_task_from_modal()?;
                }
                TaskFormFocus::CancelButton => {
                    self.view = AppView::TaskList;
                }
                _ => {
                    self.save_task_from_modal()?;
                }
            },
            KeyCode::Left => match state.focus {
                TaskFormFocus::Status => state.cycle_status_backward(),
                TaskFormFocus::Priority => state.cycle_priority_backward(),
                _ => {}
            },
            KeyCode::Right => match state.focus {
                TaskFormFocus::Status => state.cycle_status_forward(),
                TaskFormFocus::Priority => state.cycle_priority_forward(),
                _ => {}
            },
            KeyCode::Char(c) => match state.focus {
                TaskFormFocus::Title => {
                    state.title.push(c);
                    state.error_message = None;
                }
                TaskFormFocus::DueDate => {
                    state.due_date.push(c);
                }
                TaskFormFocus::Tags => {
                    state.tags_input.push(c);
                }
                TaskFormFocus::Status => {
                    if c == ' ' {
                        state.cycle_status_forward();
                    }
                }
                TaskFormFocus::Priority => {
                    if c == ' ' {
                        state.cycle_priority_forward();
                    }
                }
                TaskFormFocus::Section => {
                    state.section.push(c);
                }
                TaskFormFocus::Notes => {
                    state.notes.push(c);
                }
                TaskFormFocus::SaveButton => {
                    if c == ' ' {
                        self.save_task_from_modal()?;
                    }
                }
                TaskFormFocus::CancelButton => {
                    if c == ' ' {
                        self.view = AppView::TaskList;
                    }
                }
            },
            KeyCode::Backspace => match state.focus {
                TaskFormFocus::Title => {
                    state.title.pop();
                    state.error_message = None;
                }
                TaskFormFocus::DueDate => {
                    state.due_date.pop();
                }
                TaskFormFocus::Tags => {
                    state.tags_input.pop();
                }
                TaskFormFocus::Section => {
                    state.section.pop();
                }
                TaskFormFocus::Notes => {
                    state.notes.pop();
                }
                _ => {}
            },
            _ => {}
        }

        Ok(())
    }

    fn save_task_from_modal(&mut self) -> io::Result<()> {
        let (task, is_edit) = match &self.view {
            AppView::TaskModal(s) => {
                if s.title.trim().is_empty() {
                    let err = self.messages().modal_err_title_empty().to_string();
                    if let AppView::TaskModal(ref mut modal_state) = self.view {
                        modal_state.error_message = Some(err);
                    }
                    return Ok(());
                }
                (s.to_task(), s.task_id.is_some())
            }
            _ => return Ok(()),
        };

        let task_id = task.id.clone();

        if is_edit {
            self.document.update_task(task);
            self.status_message = Some(self.messages().msg_task_updated().to_string());
        } else {
            let section = task.section.clone();
            self.document.add_task(task, section.as_deref());
            self.status_message = Some(self.messages().msg_task_created().to_string());
        }

        self.save_document()?;

        // Track the created or edited task in List view
        let sorted = self.visible_tasks();
        if let Some(pos) = sorted.iter().position(|t| t.id == task_id) {
            self.selected_task_index = pos;
        } else if self.selected_task_index >= sorted.len() && !sorted.is_empty() {
            self.selected_task_index = sorted.len() - 1;
        }

        // Track in Kanban view
        let kanban_tasks = self.get_kanban_tasks(self.kanban_col_index);
        if let Some(pos) = kanban_tasks.iter().position(|t| t.id == task_id) {
            self.kanban_row_index = pos;
        }

        self.view = AppView::TaskList;

        Ok(())
    }

    fn handle_confirm_delete_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let state = match &mut self.view {
            AppView::ConfirmDelete(s) => s,
            _ => return Ok(()),
        };

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.view = AppView::TaskList;
            }
            KeyCode::Tab | KeyCode::Left | KeyCode::Right => {
                state.toggle_focus();
            }
            KeyCode::Enter | KeyCode::Char(' ') => match state.focus {
                ConfirmFocus::Confirm => {
                    match &state.action {
                        ConfirmAction::DeleteTask { task_id, .. } => {
                            self.document.remove_task(task_id);
                            self.save_document()?;
                            self.status_message =
                                Some(self.messages().msg_task_deleted().to_string());
                        }
                        ConfirmAction::PurgeCompleted { .. } => {
                            let purged = self.document.remove_completed_tasks();
                            self.save_document()?;
                            self.status_message =
                                Some(self.messages().msg_completed_purged(purged));
                        }
                    }

                    let task_count = self.visible_tasks().len();
                    if self.selected_task_index >= task_count && task_count > 0 {
                        self.selected_task_index = task_count - 1;
                    } else if task_count == 0 {
                        self.selected_task_index = 0;
                    }

                    let kanban_count = self.get_kanban_tasks(self.kanban_col_index).len();
                    if self.kanban_row_index >= kanban_count && kanban_count > 0 {
                        self.kanban_row_index = kanban_count - 1;
                    } else if kanban_count == 0 {
                        self.kanban_row_index = 0;
                    }

                    self.view = AppView::TaskList;
                }
                ConfirmFocus::Cancel => {
                    self.view = AppView::TaskList;
                }
            },
            _ => {}
        }

        Ok(())
    }

    fn handle_settings_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let messages = self.messages();
        let state = match &mut self.view {
            AppView::Settings(s) => s,
            _ => return Ok(()),
        };

        // 1. If Port sub-dialog is open
        if let Some(dialog) = &mut state.port_dialog {
            match key.code {
                KeyCode::Esc => {
                    state.port_dialog = None;
                }
                KeyCode::Enter => {
                    state.confirm_port_dialog(&messages);
                }
                KeyCode::Char(c) if c.is_ascii_digit() => {
                    if dialog.input.len() < 5 {
                        dialog.input.push(c);
                        dialog.error_message = None;
                    }
                }
                KeyCode::Backspace => {
                    dialog.input.pop();
                    dialog.error_message = None;
                }
                _ => {}
            }
            return Ok(());
        }

        // 2. If status sub-dialog is open (Add or Edit status)
        if state.editing_dialog.is_some() {
            match key.code {
                KeyCode::Esc => {
                    state.cancel_dialog();
                }
                KeyCode::Enter => {
                    state.confirm_dialog(&messages);
                }
                KeyCode::Char(c) => {
                    if let Some(dialog) = &mut state.editing_dialog {
                        dialog.input.push(c);
                        dialog.error_message = None;
                    }
                }
                KeyCode::Backspace => {
                    if let Some(dialog) = &mut state.editing_dialog {
                        dialog.input.pop();
                        dialog.error_message = None;
                    }
                }
                _ => {}
            }
            return Ok(());
        }

        // 3. Main Settings navigation
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('c') | KeyCode::Char('o') => {
                self.view = AppView::TaskList;
            }
            KeyCode::Tab => {
                state.focus = match state.focus {
                    SettingsFocus::LayoutToggle => SettingsFocus::HideCompletedToggle,
                    SettingsFocus::HideCompletedToggle => SettingsFocus::ThemeToggle,
                    SettingsFocus::ThemeToggle => SettingsFocus::LanguageToggle,
                    SettingsFocus::LanguageToggle => SettingsFocus::ServerToggle,
                    SettingsFocus::ServerToggle => SettingsFocus::StatusList,
                    SettingsFocus::StatusList => SettingsFocus::SaveButton,
                    SettingsFocus::SaveButton => SettingsFocus::BackButton,
                    SettingsFocus::BackButton => SettingsFocus::LayoutToggle,
                };
            }
            KeyCode::BackTab => {
                state.focus = match state.focus {
                    SettingsFocus::LayoutToggle => SettingsFocus::BackButton,
                    SettingsFocus::HideCompletedToggle => SettingsFocus::LayoutToggle,
                    SettingsFocus::ThemeToggle => SettingsFocus::HideCompletedToggle,
                    SettingsFocus::LanguageToggle => SettingsFocus::ThemeToggle,
                    SettingsFocus::ServerToggle => SettingsFocus::LanguageToggle,
                    SettingsFocus::StatusList => SettingsFocus::ServerToggle,
                    SettingsFocus::SaveButton => SettingsFocus::StatusList,
                    SettingsFocus::BackButton => SettingsFocus::SaveButton,
                };
            }
            KeyCode::Left | KeyCode::Right => match state.focus {
                SettingsFocus::LayoutToggle => state.toggle_layout(),
                SettingsFocus::HideCompletedToggle => state.toggle_hide_completed(),
                SettingsFocus::ThemeToggle => state.cycle_theme_variant(key.code == KeyCode::Right),
                SettingsFocus::LanguageToggle => state.cycle_language(),
                SettingsFocus::ServerToggle => state.toggle_server(),
                _ => {}
            },
            KeyCode::Char('1') => match state.focus {
                SettingsFocus::LayoutToggle => {
                    state.layout = ListLayout::Horizontal;
                    state.status_message = Some("Layout: Horizontal".to_string());
                }
                SettingsFocus::HideCompletedToggle => {
                    state.hide_completed = false;
                    state.status_message = Some("Erledigte Aufgaben: Angezeigt".to_string());
                }
                SettingsFocus::ThemeToggle => {
                    state.set_theme_variant_index(0);
                }
                SettingsFocus::LanguageToggle => {
                    state.language = LanguageChoice::Auto;
                    state.status_message = Some("Language: Auto (System)".to_string());
                }
                SettingsFocus::ServerToggle => {
                    state.server_enabled = false;
                    state.status_message = Some("Web Server: Disabled".to_string());
                }
                _ => {}
            },
            KeyCode::Char('2') => match state.focus {
                SettingsFocus::LayoutToggle => {
                    state.layout = ListLayout::Vertical;
                    state.status_message = Some("Layout: Vertical".to_string());
                }
                SettingsFocus::HideCompletedToggle => {
                    state.hide_completed = true;
                    state.status_message = Some("Erledigte Aufgaben: Ausgeblendet".to_string());
                }
                SettingsFocus::ThemeToggle => {
                    state.set_theme_variant_index(1);
                }
                SettingsFocus::LanguageToggle => {
                    state.language = LanguageChoice::De;
                    state.status_message = Some("Language: Deutsch".to_string());
                }
                SettingsFocus::ServerToggle => {
                    state.server_enabled = true;
                    state.status_message =
                        Some(format!("Web Server: Enabled (Port {})", state.server_port));
                }
                _ => {}
            },
            KeyCode::Char('3') => match state.focus {
                SettingsFocus::ThemeToggle => {
                    state.set_theme_variant_index(2);
                }
                SettingsFocus::LanguageToggle => {
                    state.language = LanguageChoice::En;
                    state.status_message = Some("Language: English".to_string());
                }
                _ => {}
            },
            KeyCode::Char('4') => {
                if state.focus == SettingsFocus::ThemeToggle {
                    state.set_theme_variant_index(3);
                }
            }
            KeyCode::Char('5') => {
                if state.focus == SettingsFocus::ThemeToggle {
                    state.set_theme_variant_index(4);
                }
            }
            KeyCode::Char('m') => {
                if state.focus == SettingsFocus::ThemeToggle {
                    state.toggle_theme_mode();
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if state.focus == SettingsFocus::StatusList {
                    if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('K')
                    {
                        state.move_selected_up();
                    } else if state.selected_index > 0 {
                        state.selected_index -= 1;
                    }
                }
            }
            KeyCode::Char('K') => {
                if state.focus == SettingsFocus::StatusList {
                    state.move_selected_up();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if state.focus == SettingsFocus::StatusList {
                    if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('J')
                    {
                        state.move_selected_down();
                    } else if !state.statuses.is_empty()
                        && state.selected_index < state.statuses.len() - 1
                    {
                        state.selected_index += 1;
                    }
                }
            }
            KeyCode::Char('J') => {
                if state.focus == SettingsFocus::StatusList {
                    state.move_selected_down();
                }
            }
            KeyCode::Char('a') => {
                state.open_add_dialog();
            }
            KeyCode::Char('p') => {
                if state.focus == SettingsFocus::ServerToggle {
                    state.open_port_dialog();
                }
            }
            KeyCode::Char('e') => {
                if state.focus == SettingsFocus::ServerToggle {
                    state.open_port_dialog();
                } else {
                    state.open_edit_dialog();
                }
            }
            KeyCode::Char('d') => {
                state.remove_selected(&messages);
            }
            KeyCode::Char(' ') => match state.focus {
                SettingsFocus::LayoutToggle => {
                    state.toggle_layout();
                }
                SettingsFocus::HideCompletedToggle => {
                    state.toggle_hide_completed();
                }
                SettingsFocus::ThemeToggle => {
                    state.toggle_theme_mode();
                }
                SettingsFocus::LanguageToggle => {
                    state.cycle_language();
                }
                SettingsFocus::ServerToggle => {
                    state.toggle_server();
                }
                SettingsFocus::StatusList => {
                    state.set_selected_as_completed();
                }
                SettingsFocus::SaveButton => {
                    self.save_settings()?;
                }
                SettingsFocus::BackButton => {
                    self.view = AppView::TaskList;
                }
            },
            KeyCode::Enter => match state.focus {
                SettingsFocus::LayoutToggle => {
                    state.toggle_layout();
                }
                SettingsFocus::HideCompletedToggle => {
                    state.toggle_hide_completed();
                }
                SettingsFocus::ThemeToggle => {
                    state.toggle_theme_mode();
                }
                SettingsFocus::LanguageToggle => {
                    state.cycle_language();
                }
                SettingsFocus::ServerToggle => {
                    state.open_port_dialog();
                }
                SettingsFocus::StatusList => {
                    state.open_edit_dialog();
                }
                SettingsFocus::SaveButton => {
                    self.save_settings()?;
                }
                SettingsFocus::BackButton => {
                    self.view = AppView::TaskList;
                }
            },
            _ => {}
        }

        Ok(())
    }

    fn save_settings(&mut self) -> io::Result<()> {
        let (
            layout,
            theme,
            dark_theme,
            light_theme,
            language,
            hide_completed,
            statuses,
            completed,
            server_enabled,
            server_port,
        ) = match &self.view {
            AppView::Settings(s) => (
                s.layout,
                s.theme,
                s.dark_theme,
                s.light_theme,
                s.language,
                s.hide_completed,
                s.statuses.clone(),
                s.completed_status.clone(),
                s.server_enabled,
                s.server_port,
            ),
            _ => return Ok(()),
        };

        let old_server_enabled = self.config.server_enabled;
        let old_server_port = self.config.server_port;

        self.config.layout = layout;
        self.config.theme = theme;
        self.config.dark_theme = dark_theme;
        self.config.light_theme = light_theme;
        self.config.language = language;
        self.config.hide_completed = hide_completed;
        self.config.statuses = statuses;
        self.config.completed_status = completed;
        self.config.server_enabled = server_enabled;
        self.config.server_port = server_port;
        self.config.save_to_dir(&self.working_dir)?;

        if server_enabled {
            if !old_server_enabled || old_server_port != server_port || self.web_server.is_none() {
                self.web_server = None;
                self.web_server = crate::web::start_web_server(
                    self.working_dir.clone(),
                    self.tasks_file
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string()),
                    server_port,
                )
                .ok();
            }
        } else {
            self.web_server = None;
        }

        self.status_message = Some(self.messages().msg_settings_saved().to_string());
        self.view = AppView::TaskList;

        Ok(())
    }

    pub fn get_kanban_tasks(&self, col_index: usize) -> Vec<&Task> {
        let Some(status_name) = self.config.statuses.get(col_index) else {
            return Vec::new();
        };

        let mut tasks: Vec<&Task> = self
            .document
            .tasks()
            .into_iter()
            .filter(|t| t.status.as_str().eq_ignore_ascii_case(status_name))
            .collect();

        if self.config.hide_completed {
            tasks.retain(|t| !t.completed);
        }

        tasks.sort_by_key(|t| t.sort_key());
        tasks
    }

    fn handle_kanban_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let col_count = self.config.statuses.len();
        if self.kanban_col_index >= col_count && col_count > 0 {
            self.kanban_col_index = col_count - 1;
        }
        let col_tasks_len = self.get_kanban_tasks(self.kanban_col_index).len();
        if self.kanban_row_index >= col_tasks_len && col_tasks_len > 0 {
            self.kanban_row_index = col_tasks_len - 1;
        } else if col_tasks_len == 0 {
            self.kanban_row_index = 0;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('1') => {
                self.active_tab = MainTab::List;
                let target_id = self
                    .get_kanban_tasks(self.kanban_col_index)
                    .get(self.kanban_row_index)
                    .map(|t| t.id.clone());
                if let Some(id) = target_id {
                    let sorted = self.visible_tasks();
                    if let Some(pos) = sorted.iter().position(|t| t.id == id) {
                        self.selected_task_index = pos;
                    }
                }
            }
            KeyCode::Char('2') => {
                self.active_tab = MainTab::Kanban;
            }
            KeyCode::Char('x') => {
                self.config.hide_completed = !self.config.hide_completed;
                self.config.save_to_dir(&self.working_dir)?;
                let count = self.get_kanban_tasks(self.kanban_col_index).len();
                if self.kanban_row_index >= count && count > 0 {
                    self.kanban_row_index = count - 1;
                }
                self.status_message = Some(
                    self.messages()
                        .msg_hide_completed_toggled(self.config.hide_completed)
                        .to_string(),
                );
            }
            KeyCode::Char('r') | KeyCode::F(5) => {
                self.reload_from_file(true)?;
            }
            KeyCode::Char('D') => {
                let completed_count = self.document.tasks().iter().filter(|t| t.completed).count();
                if completed_count == 0 {
                    self.status_message =
                        Some(self.messages().msg_no_completed_to_purge().to_string());
                } else {
                    self.view =
                        AppView::ConfirmDelete(ConfirmModalState::new_purge(completed_count));
                }
            }
            KeyCode::Char('c') | KeyCode::Char('o') => {
                let settings = SettingsState::new(
                    self.config.layout,
                    self.config.theme,
                    self.config.dark_theme,
                    self.config.light_theme,
                    self.config.language,
                    self.config.hide_completed,
                    self.config.statuses.clone(),
                    self.config.completed_status.clone(),
                    self.config.server_enabled,
                    self.config.server_port,
                );
                self.view = AppView::Settings(settings);
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('H') {
                    self.shift_kanban_card(-1)?;
                } else if self.kanban_col_index > 0 {
                    self.kanban_col_index -= 1;
                    self.kanban_row_index = 0;
                }
            }
            KeyCode::Char('H') => {
                self.shift_kanban_card(-1)?;
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('L') {
                    self.shift_kanban_card(1)?;
                } else if col_count > 0 && self.kanban_col_index < col_count - 1 {
                    self.kanban_col_index += 1;
                    self.kanban_row_index = 0;
                }
            }
            KeyCode::Char('L') => {
                self.shift_kanban_card(1)?;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.kanban_row_index > 0 {
                    self.kanban_row_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let tasks = self.get_kanban_tasks(self.kanban_col_index);
                if !tasks.is_empty() && self.kanban_row_index < tasks.len() - 1 {
                    self.kanban_row_index += 1;
                }
            }
            KeyCode::Char('a') => {
                let mut modal = TaskFormState::for_new_task(self.config.statuses.clone());
                if let Some(col_status) = self.config.statuses.get(self.kanban_col_index) {
                    modal.selected_status = col_status.clone();
                }
                self.view = AppView::TaskModal(modal);
            }
            KeyCode::Char('e') => {
                let tasks = self.get_kanban_tasks(self.kanban_col_index);
                if let Some(task) = tasks.get(self.kanban_row_index) {
                    let modal = TaskFormState::for_edit_task(task, self.config.statuses.clone());
                    self.view = AppView::TaskModal(modal);
                }
            }
            KeyCode::Delete | KeyCode::Char('d') => {
                let tasks = self.get_kanban_tasks(self.kanban_col_index);
                if let Some(task) = tasks.get(self.kanban_row_index) {
                    let modal = ConfirmModalState::new(task.id.clone(), task.title.clone());
                    self.view = AppView::ConfirmDelete(modal);
                }
            }
            KeyCode::Char(' ') => {
                let tasks = self.get_kanban_tasks(self.kanban_col_index);
                if let Some(task) = tasks.get(self.kanban_row_index) {
                    let task_id = task.id.clone();
                    self.document.toggle_task(&task_id);
                    self.save_document()?;
                    let updated_tasks = self.get_kanban_tasks(self.kanban_col_index);
                    if let Some(pos) = updated_tasks.iter().position(|t| t.id == task_id) {
                        self.kanban_row_index = pos;
                    } else if self.kanban_row_index >= updated_tasks.len()
                        && !updated_tasks.is_empty()
                    {
                        self.kanban_row_index = updated_tasks.len() - 1;
                    }
                    self.status_message = Some(self.messages().msg_task_toggled().to_string());
                }
            }
            _ => {}
        }

        Ok(())
    }

    fn shift_kanban_card(&mut self, direction: isize) -> io::Result<()> {
        let col_count = self.config.statuses.len();
        if col_count == 0 {
            return Ok(());
        }

        let tasks = self.get_kanban_tasks(self.kanban_col_index);
        let Some(target_task) = tasks.get(self.kanban_row_index) else {
            return Ok(());
        };
        let target_id = target_task.id.clone();

        let new_col = if direction < 0 {
            if self.kanban_col_index > 0 {
                self.kanban_col_index - 1
            } else {
                return Ok(());
            }
        } else if self.kanban_col_index + 1 < col_count {
            self.kanban_col_index + 1
        } else {
            return Ok(());
        };

        let new_status = self.config.statuses[new_col].clone();
        if let Some(task_mut) = self.document.find_task_mut(&target_id) {
            task_mut.status = TaskStatus::new(&new_status);
            self.save_document()?;
            self.status_message = Some(self.messages().msg_task_shifted(&new_status));
            self.kanban_col_index = new_col;
            let dest_tasks = self.get_kanban_tasks(new_col);
            if let Some(pos) = dest_tasks.iter().position(|t| t.id == target_id) {
                self.kanban_row_index = pos;
            } else {
                self.kanban_row_index = dest_tasks.len().saturating_sub(1);
            }
        }

        Ok(())
    }

    pub fn save_document(&mut self) -> io::Result<()> {
        if let Some(path) = &self.tasks_file {
            self.document.ensure_unique_ids();
            let serialized = serialize(&self.document);
            fs::write(path, serialized)?;
            self.last_file_modified = fs::metadata(path).and_then(|m| m.modified()).ok();
            self.last_mtime_check = Instant::now();
        }
        Ok(())
    }

    pub fn reload_from_file(&mut self, is_manual: bool) -> io::Result<bool> {
        let Some(ref path) = self.tasks_file else {
            return Ok(false);
        };

        let current_selected_id = self
            .visible_tasks()
            .get(self.selected_task_index)
            .map(|t| t.id.clone());

        let content = fs::read_to_string(path)?;
        let mut document = parse(&content);
        let ids_assigned = document.ensure_unique_ids();
        if ids_assigned {
            let serialized = serialize(&document);
            let _ = fs::write(path, serialized);
        }
        self.document = document;
        self.last_file_modified = fs::metadata(path).and_then(|m| m.modified()).ok();

        // Restore selection
        let visible = self.visible_tasks();
        if let Some(ref id) = current_selected_id {
            if let Some(pos) = visible.iter().position(|t| t.id == *id) {
                self.selected_task_index = pos;
            } else if self.selected_task_index >= visible.len() {
                self.selected_task_index = visible.len().saturating_sub(1);
            }
        } else if self.selected_task_index >= visible.len() {
            self.selected_task_index = visible.len().saturating_sub(1);
        }

        // Clamp kanban selection if in Kanban view
        let col_count = self.config.statuses.len();
        if self.kanban_col_index >= col_count && col_count > 0 {
            self.kanban_col_index = col_count - 1;
        }
        let col_tasks_len = self.get_kanban_tasks(self.kanban_col_index).len();
        if self.kanban_row_index >= col_tasks_len && col_tasks_len > 0 {
            self.kanban_row_index = col_tasks_len - 1;
        } else if col_tasks_len == 0 {
            self.kanban_row_index = 0;
        }

        if is_manual {
            self.status_message = Some(self.messages().msg_manual_reload().to_string());
        } else {
            self.status_message = Some(self.messages().msg_external_reload().to_string());
        }

        Ok(true)
    }

    pub fn tick(&mut self) -> io::Result<bool> {
        let now = Instant::now();
        if now.duration_since(self.last_mtime_check) < Duration::from_millis(250) {
            return Ok(false);
        }
        self.last_mtime_check = now;

        // Pause auto-reload while user is actively editing in modals or onboarding
        match &self.view {
            AppView::TaskModal(_) | AppView::Onboarding(_) => {
                return Ok(false);
            }
            _ => {}
        }

        let Some(ref path) = self.tasks_file else {
            return Ok(false);
        };

        let current_mtime = match fs::metadata(path).and_then(|m| m.modified()) {
            Ok(m) => m,
            Err(_) => return Ok(false),
        };

        if let Some(last_mtime) = self.last_file_modified {
            if current_mtime > last_mtime {
                return self.reload_from_file(false);
            }
        } else {
            self.last_file_modified = Some(current_mtime);
        }

        Ok(false)
    }

    pub fn render(&self, frame: &mut Frame) {
        let messages = self.messages();
        let theme = self.config.active_theme();

        // Base view: TaskList, Onboarding or Settings
        match &self.view {
            AppView::Onboarding(state) => {
                onboarding::render(state, &messages, &theme, frame);
                return;
            }
            AppView::Settings(state) => {
                let live_theme = state.current_theme();
                settings::render(state, &messages, &live_theme, frame);
                return;
            }
            AppView::TaskList | AppView::TaskModal(_) | AppView::ConfirmDelete(_) => {
                match self.active_tab {
                    MainTab::List => {
                        render_main_view(
                            crate::ui::task_list::MainViewContext {
                                document: &self.document,
                                selected_index: self.selected_task_index,
                                layout_mode: self.config.layout,
                                hide_completed: self.config.hide_completed,
                                web_server_port: self.web_server_port(),
                                tasks_file: self.tasks_file.as_deref(),
                                status_message: self.status_message.as_deref(),
                                messages: &messages,
                                theme: &theme,
                            },
                            frame,
                        );
                    }
                    MainTab::Kanban => {
                        render_kanban_board(
                            crate::ui::kanban::KanbanContext {
                                document: &self.document,
                                statuses: &self.config.statuses,
                                completed_status: &self.config.completed_status,
                                hide_completed: self.config.hide_completed,
                                web_server_port: self.web_server_port(),
                                selected_col: self.kanban_col_index,
                                selected_row: self.kanban_row_index,
                                tasks_file: self.tasks_file.as_deref(),
                                status_message: self.status_message.as_deref(),
                                messages: &messages,
                                theme: &theme,
                            },
                            frame,
                        );
                    }
                }
            }
        }

        // Overlay Modals
        match &self.view {
            AppView::TaskModal(form_state) => {
                task_modal::render(form_state, &messages, &theme, frame);
            }
            AppView::ConfirmDelete(confirm_state) => {
                confirm_modal::render(confirm_state, &messages, &theme, frame);
            }
            _ => {}
        }
    }
}
