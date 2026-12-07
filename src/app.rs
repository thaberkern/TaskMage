use crate::config::{Config, ListLayout, PathResolution, init_tasks_file, resolve_tasks_path};
use crate::domain::{Document, Task, TaskStatus};
use crate::storage::{parse, serialize};
use crate::ui::confirm_modal::{self, ConfirmFocus, ConfirmModalState};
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
}

impl App {
    pub fn new(cli_file: Option<&str>, working_dir: PathBuf) -> io::Result<Self> {
        let loaded_config = Config::load_from_dir(&working_dir)?.unwrap_or_default();

        match resolve_tasks_path(cli_file, &working_dir)? {
            PathResolution::Resolved(path) => {
                let _ = init_tasks_file(&path)?;
                let content = fs::read_to_string(&path)?;
                let document = parse(&content);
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
                    status_message: Some("Aufgaben geladen.".to_string()),
                    should_quit: false,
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
            }),
        }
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
        self.config = config;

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
            KeyCode::Char('a') => {
                let modal = TaskFormState::for_new_task(self.config.statuses.clone());
                self.view = AppView::TaskModal(modal);
            }
            KeyCode::Char('e') => {
                let tasks = self.document.tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let modal = TaskFormState::for_edit_task(task, self.config.statuses.clone());
                    self.view = AppView::TaskModal(modal);
                }
            }
            KeyCode::Char('d') => {
                let tasks = self.document.tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let modal = ConfirmModalState::new(task.id.clone(), task.title.clone());
                    self.view = AppView::ConfirmDelete(modal);
                }
            }
            KeyCode::Char(' ') => {
                let tasks = self.document.tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let task_id = task.id.clone();
                    self.document.toggle_task(&task_id);
                    self.save_document()?;
                    self.status_message = Some("Task-Status umgeschaltet.".to_string());
                }
            }
            KeyCode::Char('s') => {
                // Cycle task status through the configured workflow steps
                let tasks = self.document.tasks();
                if let Some(task) = tasks.get(self.selected_task_index) {
                    let task_id = task.id.clone();
                    if let Some(task_mut) = self.document.find_task_mut(&task_id) {
                        task_mut.cycle_status(&self.config.statuses);
                        let new_status = task_mut.status.to_string();
                        self.save_document()?;
                        self.status_message = Some(format!("Status geändert auf: {new_status}"));
                    }
                }
            }
            KeyCode::Char('1') => {
                self.active_tab = MainTab::List;
            }
            KeyCode::Char('2') => {
                self.active_tab = MainTab::Kanban;
                self.kanban_row_index = 0;
            }
            KeyCode::Char('c') | KeyCode::Char('o') => {
                let settings = SettingsState::new(
                    self.config.layout,
                    self.config.statuses.clone(),
                    self.config.completed_status.clone(),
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
                    if let AppView::TaskModal(ref mut modal_state) = self.view {
                        modal_state.error_message = Some("Bitte gib einen Titel an!".to_string());
                    }
                    return Ok(());
                }
                (s.to_task(), s.task_id.is_some())
            }
            _ => return Ok(()),
        };

        if is_edit {
            self.document.update_task(task);
            self.status_message = Some("Aufgabe aktualisiert.".to_string());
        } else {
            let section = task.section.clone();
            self.document.add_task(task, section.as_deref());
            let tasks_len = self.document.tasks().len();
            if tasks_len > 0 {
                self.selected_task_index = tasks_len - 1;
            }
            self.status_message = Some("Neue Aufgabe erstellt.".to_string());
        }

        self.save_document()?;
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
            KeyCode::Enter => match state.focus {
                ConfirmFocus::Confirm => {
                    let task_id = state.task_id.clone();
                    self.document.remove_task(&task_id);
                    let task_count = self.document.tasks().len();
                    if self.selected_task_index >= task_count && task_count > 0 {
                        self.selected_task_index = task_count - 1;
                    }
                    self.save_document()?;
                    self.status_message = Some("Aufgabe gelöscht.".to_string());
                    self.view = AppView::TaskList;
                }
                ConfirmFocus::Cancel => {
                    self.view = AppView::TaskList;
                }
            },
            KeyCode::Char(' ') => match state.focus {
                ConfirmFocus::Confirm => {
                    let task_id = state.task_id.clone();
                    self.document.remove_task(&task_id);
                    let task_count = self.document.tasks().len();
                    if self.selected_task_index >= task_count && task_count > 0 {
                        self.selected_task_index = task_count - 1;
                    }
                    self.save_document()?;
                    self.status_message = Some("Aufgabe gelöscht.".to_string());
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
        let state = match &mut self.view {
            AppView::Settings(s) => s,
            _ => return Ok(()),
        };

        // 1. If sub-dialog is open (Add or Edit status)
        if state.editing_dialog.is_some() {
            match key.code {
                KeyCode::Esc => {
                    state.cancel_dialog();
                }
                KeyCode::Enter => {
                    state.confirm_dialog();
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

        // 2. Main Settings navigation
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('c') | KeyCode::Char('o') => {
                self.view = AppView::TaskList;
            }
            KeyCode::Tab => {
                state.focus = match state.focus {
                    SettingsFocus::LayoutToggle => SettingsFocus::StatusList,
                    SettingsFocus::StatusList => SettingsFocus::SaveButton,
                    SettingsFocus::SaveButton => SettingsFocus::BackButton,
                    SettingsFocus::BackButton => SettingsFocus::LayoutToggle,
                };
            }
            KeyCode::BackTab => {
                state.focus = match state.focus {
                    SettingsFocus::LayoutToggle => SettingsFocus::BackButton,
                    SettingsFocus::StatusList => SettingsFocus::LayoutToggle,
                    SettingsFocus::SaveButton => SettingsFocus::StatusList,
                    SettingsFocus::BackButton => SettingsFocus::SaveButton,
                };
            }
            KeyCode::Left | KeyCode::Right => {
                if state.focus == SettingsFocus::LayoutToggle {
                    state.toggle_layout();
                }
            }
            KeyCode::Char('1') => {
                if state.focus == SettingsFocus::LayoutToggle {
                    state.layout = ListLayout::Horizontal;
                    state.status_message =
                        Some("Layout geändert auf: Nebeneinander (Horizontal)".to_string());
                }
            }
            KeyCode::Char('2') => {
                if state.focus == SettingsFocus::LayoutToggle {
                    state.layout = ListLayout::Vertical;
                    state.status_message =
                        Some("Layout geändert auf: Untereinander (Vertikal)".to_string());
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
            KeyCode::Char('e') => {
                state.open_edit_dialog();
            }
            KeyCode::Char('d') => {
                state.remove_selected();
            }
            KeyCode::Char(' ') => match state.focus {
                SettingsFocus::LayoutToggle => {
                    state.toggle_layout();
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
        let (layout, statuses, completed) = match &self.view {
            AppView::Settings(s) => (s.layout, s.statuses.clone(), s.completed_status.clone()),
            _ => return Ok(()),
        };

        self.config.layout = layout;
        self.config.statuses = statuses;
        self.config.completed_status = completed;
        self.config.save_to_dir(&self.working_dir)?;

        self.status_message = Some("Einstellungen gespeichert.".to_string());
        self.view = AppView::TaskList;

        Ok(())
    }

    pub fn get_kanban_tasks(&self, col_index: usize) -> Vec<&Task> {
        let Some(status_name) = self.config.statuses.get(col_index) else {
            return Vec::new();
        };

        self.document
            .tasks()
            .into_iter()
            .filter(|t| {
                if t.status.as_str().eq_ignore_ascii_case(status_name) {
                    true
                } else if status_name.eq_ignore_ascii_case(&self.config.completed_status) {
                    t.status.is_done()
                } else if status_name.eq_ignore_ascii_case("offen") {
                    !t.status.is_done()
                        && !self
                            .config
                            .statuses
                            .iter()
                            .any(|s| s.eq_ignore_ascii_case(t.status.as_str()))
                } else {
                    false
                }
            })
            .collect()
    }

    fn handle_kanban_key(&mut self, key: KeyEvent) -> io::Result<()> {
        let col_count = self.config.statuses.len();

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('1') => {
                self.active_tab = MainTab::List;
            }
            KeyCode::Char('2') => {
                self.active_tab = MainTab::Kanban;
            }
            KeyCode::Char('c') | KeyCode::Char('o') => {
                let settings = SettingsState::new(
                    self.config.layout,
                    self.config.statuses.clone(),
                    self.config.completed_status.clone(),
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
            KeyCode::Char('d') => {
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
                    self.status_message = Some("Task-Status umgeschaltet.".to_string());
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
            self.status_message = Some(format!("Aufgabe verschoben nach '{new_status}'."));
            self.kanban_col_index = new_col;
            let dest_len = self.get_kanban_tasks(new_col).len();
            self.kanban_row_index = dest_len.saturating_sub(1);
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
        // Base view: TaskList, Onboarding or Settings
        match &self.view {
            AppView::Onboarding(state) => {
                onboarding::render(state, frame);
                return;
            }
            AppView::Settings(state) => {
                settings::render(state, frame);
                return;
            }
            AppView::TaskList | AppView::TaskModal(_) | AppView::ConfirmDelete(_) => {
                match self.active_tab {
                    MainTab::List => {
                        render_main_view(
                            &self.document,
                            self.selected_task_index,
                            self.config.layout,
                            self.tasks_file.as_deref(),
                            self.status_message.as_deref(),
                            frame,
                        );
                    }
                    MainTab::Kanban => {
                        render_kanban_board(
                            crate::ui::kanban::KanbanContext {
                                document: &self.document,
                                statuses: &self.config.statuses,
                                completed_status: &self.config.completed_status,
                                selected_col: self.kanban_col_index,
                                selected_row: self.kanban_row_index,
                                tasks_file: self.tasks_file.as_deref(),
                                status_message: self.status_message.as_deref(),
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
                task_modal::render(form_state, frame);
            }
            AppView::ConfirmDelete(confirm_state) => {
                confirm_modal::render(confirm_state, frame);
            }
            _ => {}
        }
    }
}
