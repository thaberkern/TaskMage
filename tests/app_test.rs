use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use taskmage::App;
use taskmage::app::{AppView, MainTab};
use taskmage::domain::Priority;
use taskmage::ui::confirm_modal::ConfirmFocus;
use taskmage::ui::task_modal::TaskFormFocus;
use tempfile::tempdir;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn test_app_first_start_onboarding_and_confirm() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let mut app = App::new(None, dir_path.clone()).unwrap();
    assert!(matches!(app.view, AppView::Onboarding(_)));
    assert!(!app.should_quit);

    // Type "my_tasks.md" and confirm
    if let AppView::Onboarding(ref mut state) = app.view {
        state.input = "my_tasks.md".to_string();
    }

    app.handle_key(key(KeyCode::Enter)).unwrap();

    // After confirm, should be in TaskList view
    assert!(matches!(app.view, AppView::TaskList));
    assert!(app.tasks_file.is_some());
    assert!(dir_path.join("my_tasks.md").is_file());
    assert!(dir_path.join(".taskmage.toml").is_file());

    // Document should contain the starter template task
    assert_eq!(app.document.tasks().len(), 1);
    let title = &app.document.tasks()[0].title;
    assert!(
        title == "Erste Aufgabe in TaskMage ausprobieren"
            || title == "Try out your first task in TaskMage"
    );
}

#[test]
fn test_app_task_navigation_and_toggle() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    // Create a markdown file with 2 tasks
    let file_path = dir_path.join("test.md");
    fs::write(
        &file_path,
        "- [ ] Task 1 <!-- id: 1 -->\n- [ ] Task 2 <!-- id: 2 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("test.md"), dir_path).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.selected_task_index, 0);

    // Down arrow -> select task 2
    app.handle_key(key(KeyCode::Down)).unwrap();
    assert_eq!(app.selected_task_index, 1);

    // Space -> toggle task 2
    app.handle_key(key(KeyCode::Char(' '))).unwrap();
    assert!(app.document.find_task("2").unwrap().completed);

    // Check disk content was updated
    let disk_content = fs::read_to_string(&file_path).unwrap();
    assert!(disk_content.contains("- [x] Task 2"));

    // 'q' -> quit
    app.handle_key(key(KeyCode::Char('q'))).unwrap();
    assert!(app.should_quit);
}

#[test]
fn test_app_add_and_edit_task_modal() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let file_path = dir_path.join("tasks.md");
    fs::write(&file_path, "# Tasks\n").unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.document.tasks().len(), 0);

    // 1. Press 'a' to open Add Modal
    app.handle_key(key(KeyCode::Char('a'))).unwrap();
    assert!(matches!(app.view, AppView::TaskModal(_)));

    // Type title: "Build feature"
    if let AppView::TaskModal(ref mut form) = app.view {
        form.title = "Build feature".to_string();
        form.due_date = "2026-12-31".to_string();
        form.priority = Priority::High;
        form.tags_input = "#core #tui".to_string();
        form.selected_status = "In Umsetzung".to_string();
        form.focus = TaskFormFocus::SaveButton;
    }

    // Save
    app.handle_key(key(KeyCode::Enter)).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.document.tasks().len(), 1);

    let created = app.document.tasks()[0];
    assert_eq!(created.title, "Build feature");
    assert_eq!(created.priority, Priority::High);
    assert_eq!(created.status.as_str(), "In Umsetzung");
    assert_eq!(created.due_date.as_deref(), Some("2026-12-31"));
    assert_eq!(created.tags, vec!["core", "tui"]);

    // 2. Press 'e' to edit the task
    app.handle_key(key(KeyCode::Char('e'))).unwrap();
    assert!(matches!(app.view, AppView::TaskModal(_)));

    if let AppView::TaskModal(ref mut form) = app.view {
        assert_eq!(form.title, "Build feature");
        form.title = "Build feature v2".to_string();
        form.due_date = "2027-01-15".to_string();
        form.priority = Priority::Medium;
        form.selected_status = "In Test".to_string();
        form.focus = TaskFormFocus::SaveButton;
    }

    // Save edit
    app.handle_key(key(KeyCode::Enter)).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.document.tasks().len(), 1);

    let updated = app.document.tasks()[0];
    assert_eq!(updated.title, "Build feature v2");
    assert_eq!(updated.priority, Priority::Medium);
    assert_eq!(updated.status.as_str(), "In Test");
    assert_eq!(updated.due_date.as_deref(), Some("2027-01-15"));

    // Verify written to disk
    let disk = fs::read_to_string(&file_path).unwrap();
    assert!(disk.contains("Build feature v2"));
    assert!(disk.contains("@status(\"In Test\")"));
    assert!(disk.contains("@due(2027-01-15)"));
}

#[test]
fn test_app_delete_task_with_confirm_modal() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let file_path = dir_path.join("tasks.md");
    fs::write(
        &file_path,
        "- [ ] Delete me <!-- id: del-1 -->\n- [ ] Keep me <!-- id: keep-2 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.document.tasks().len(), 2);

    // 1. Press 'd' -> opens ConfirmDelete modal
    app.handle_key(key(KeyCode::Char('d'))).unwrap();
    assert!(matches!(app.view, AppView::ConfirmDelete(_)));

    // Cancel first
    if let AppView::ConfirmDelete(ref mut confirm) = app.view {
        confirm.focus = ConfirmFocus::Cancel;
    }
    app.handle_key(key(KeyCode::Enter)).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.document.tasks().len(), 2);

    // 2. Press 'd' again and confirm deletion
    app.handle_key(key(KeyCode::Char('d'))).unwrap();
    if let AppView::ConfirmDelete(ref mut confirm) = app.view {
        confirm.focus = ConfirmFocus::Confirm;
    }
    app.handle_key(key(KeyCode::Enter)).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.document.tasks().len(), 1);
    assert_eq!(app.document.tasks()[0].title, "Keep me");

    // Check disk
    let disk = fs::read_to_string(&file_path).unwrap();
    assert!(!disk.contains("Delete me"));
    assert!(disk.contains("Keep me"));
}

#[test]
fn test_app_cycle_status_workflow() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let config = taskmage::Config::new("tasks.md").with_statuses(
        vec![
            "In Planung".to_string(),
            "Offen".to_string(),
            "In Umsetzung".to_string(),
            "In Test".to_string(),
            "Erledigt".to_string(),
        ],
        "Erledigt",
    );
    config.save_to_dir(&dir_path).unwrap();

    let file_path = dir_path.join("tasks.md");
    fs::write(
        &file_path,
        "- [ ] Workflow task @status(\"Offen\") <!-- id: w-1 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(
        app.document.find_task("w-1").unwrap().status.as_str(),
        "Offen"
    );

    // 's' cycles status to "In Umsetzung"
    app.handle_key(key(KeyCode::Char('s'))).unwrap();
    assert_eq!(
        app.document.find_task("w-1").unwrap().status.as_str(),
        "In Umsetzung"
    );

    // 's' again cycles status to "In Test"
    app.handle_key(key(KeyCode::Char('s'))).unwrap();
    assert_eq!(
        app.document.find_task("w-1").unwrap().status.as_str(),
        "In Test"
    );

    // 's' again cycles status to "Erledigt"
    app.handle_key(key(KeyCode::Char('s'))).unwrap();
    assert_eq!(
        app.document.find_task("w-1").unwrap().status.as_str(),
        "Erledigt"
    );
}

#[test]
fn test_app_settings_view_and_modify_statuses() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let mut app = App::new(Some("tasks.md"), dir_path.clone()).unwrap();
    assert!(matches!(app.view, AppView::TaskList));

    // 1. Press 'c' -> enters Settings view
    app.handle_key(key(KeyCode::Char('c'))).unwrap();
    assert!(matches!(app.view, AppView::Settings(_)));

    // 2. Toggle layout orientation to Vertical
    app.handle_key(key(KeyCode::Char('2'))).unwrap();

    // Tab to HideCompletedToggle
    app.handle_key(key(KeyCode::Tab)).unwrap();

    // 3. Tab to ThemeToggle and select Light
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Char('m'))).unwrap();

    // 4. Tab to LanguageToggle and select English (3)
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Char('3'))).unwrap();

    // 5. Tab through ServerToggle to focus StatusList
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Tab)).unwrap();

    // 6. Add new status "QA Verification"
    app.handle_key(key(KeyCode::Char('a'))).unwrap();
    if let AppView::Settings(ref mut s) = app.view {
        assert!(s.editing_dialog.is_some());
        if let Some(ref mut d) = s.editing_dialog {
            d.input = "QA Verification".to_string();
        }
    }
    // Confirm add dialog
    app.handle_key(key(KeyCode::Enter)).unwrap();

    if let AppView::Settings(ref s) = app.view {
        assert!(s.editing_dialog.is_none());
        assert!(s.statuses.contains(&"QA Verification".to_string()));
    }

    // 6. Move "QA Verification" up with 'K'
    if let AppView::Settings(ref mut s) = app.view {
        let last_idx = s.statuses.len() - 1;
        s.selected_index = last_idx;
    }
    app.handle_key(key(KeyCode::Char('K'))).unwrap();

    // 7. Set as completed status with Space
    app.handle_key(key(KeyCode::Char(' '))).unwrap();
    if let AppView::Settings(ref s) = app.view {
        assert_eq!(s.completed_status, "QA Verification");
    }

    // 8. Navigate to Save button (Tab) and press Enter
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Enter)).unwrap();

    // Should return to TaskList and update config
    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.config.layout, taskmage::config::ListLayout::Vertical);
    assert_eq!(app.config.theme, taskmage::ui::theme::ThemeMode::Light);
    assert_eq!(app.config.language, taskmage::i18n::LanguageChoice::En);
    assert!(app.config.statuses.contains(&"QA Verification".to_string()));
    assert_eq!(app.config.completed_status, "QA Verification");

    // Check .taskmage.toml was written to disk
    let config_file = dir_path.join(".taskmage.toml");
    assert!(config_file.is_file());
    let config_content = fs::read_to_string(&config_file).unwrap();
    assert!(config_content.contains("layout = \"vertical\""));
    assert!(config_content.contains("theme = \"light\""));
    assert!(config_content.contains("language = \"en\""));
    assert!(config_content.contains("QA Verification"));
    assert!(config_content.contains("completed_status = \"QA Verification\""));
}

#[test]
fn test_app_kanban_board_tab_navigation_and_card_shift() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let config = taskmage::Config::new("tasks.md").with_statuses(
        vec![
            "In Planung".to_string(),
            "Offen".to_string(),
            "In Umsetzung".to_string(),
            "In Test".to_string(),
            "Erledigt".to_string(),
        ],
        "Erledigt",
    );
    config.save_to_dir(&dir_path).unwrap();

    let file_path = dir_path.join("tasks.md");
    fs::write(
        &file_path,
        "- [ ] Item A @status(\"In Planung\") <!-- id: a-1 -->\n- [ ] Item B @status(\"In Umsetzung\") <!-- id: b-1 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.active_tab, MainTab::List);

    // 1. Switch to Kanban tab with '2'
    app.handle_key(key(KeyCode::Char('2'))).unwrap();
    assert_eq!(app.active_tab, MainTab::Kanban);
    assert_eq!(app.kanban_col_index, 0);

    // Column 0 is "In Planung", contains "Item A"
    let col0_tasks = app.get_kanban_tasks(0);
    assert_eq!(col0_tasks.len(), 1);
    assert_eq!(col0_tasks[0].title, "Item A");

    // 2. Shift "Item A" to the next column with 'L'
    app.handle_key(key(KeyCode::Char('L'))).unwrap();

    // Now in column 1 ("Offen")
    assert_eq!(app.kanban_col_index, 1);
    let col1_tasks = app.get_kanban_tasks(1);
    assert_eq!(col1_tasks.len(), 1);
    assert_eq!(col1_tasks[0].title, "Item A");
    assert_eq!(col1_tasks[0].status.as_str(), "Offen");

    // 3. Navigate right to column 2 ("In Umsetzung") with 'l'
    app.handle_key(key(KeyCode::Char('l'))).unwrap();
    assert_eq!(app.kanban_col_index, 2);
    let col2_tasks = app.get_kanban_tasks(2);
    assert_eq!(col2_tasks.len(), 1);
    assert_eq!(col2_tasks[0].title, "Item B");

    // 4. Create new task with 'a' from column 2 -> status should preset to "In Umsetzung"
    app.handle_key(key(KeyCode::Char('a'))).unwrap();
    assert!(matches!(app.view, AppView::TaskModal(_)));

    if let AppView::TaskModal(ref mut modal) = app.view {
        assert_eq!(modal.selected_status, "In Umsetzung");
        modal.title = "Item C".to_string();
    }
    // Save new task
    app.handle_key(key(KeyCode::Enter)).unwrap();
    assert_eq!(app.active_tab, MainTab::Kanban);

    let col2_tasks_updated = app.get_kanban_tasks(2);
    assert_eq!(col2_tasks_updated.len(), 2);

    // 5. Switch back to List tab with '1'
    app.handle_key(key(KeyCode::Char('1'))).unwrap();
    assert_eq!(app.active_tab, MainTab::List);
    assert_eq!(app.document.tasks().len(), 3);
}

#[test]
fn test_actions_modify_exact_selected_task_even_without_ids() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    // File with tasks having NO IDs at all
    let file_path = dir_path.join("tasks.md");
    fs::write(&file_path, "- [ ] Alpha\n- [ ] Beta\n- [ ] Gamma\n").unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.document.tasks().len(), 3);

    // Verify all tasks were assigned unique non-empty IDs
    let t0_id = app.document.sorted_tasks()[0].id.clone();
    let t1_id = app.document.sorted_tasks()[1].id.clone();
    let t2_id = app.document.sorted_tasks()[2].id.clone();
    assert!(!t0_id.is_empty());
    assert!(!t1_id.is_empty());
    assert!(!t2_id.is_empty());
    assert_ne!(t0_id, t1_id);
    assert_ne!(t1_id, t2_id);

    // Select second item ("Beta")
    app.handle_key(key(KeyCode::Down)).unwrap();
    assert_eq!(app.selected_task_index, 1);
    assert_eq!(
        app.document.sorted_tasks()[app.selected_task_index].title,
        "Beta"
    );

    // Press Space to toggle "Beta"
    app.handle_key(key(KeyCode::Char(' '))).unwrap();

    // Verify ONLY Beta was completed, Alpha and Gamma remain open
    assert!(!app.document.find_task(&t0_id).unwrap().completed);
    assert!(app.document.find_task(&t1_id).unwrap().completed);
    assert!(!app.document.find_task(&t2_id).unwrap().completed);

    // Verify selection cursor followed "Beta" to its new sorted position (completed tasks sort to the bottom)
    assert_eq!(
        app.document.sorted_tasks()[app.selected_task_index].id,
        t1_id
    );
    assert_eq!(
        app.document.sorted_tasks()[app.selected_task_index].title,
        "Beta"
    );

    // Press Space again -> should untoggle "Beta"
    app.handle_key(key(KeyCode::Char(' '))).unwrap();
    assert!(!app.document.find_task(&t1_id).unwrap().completed);
    assert_eq!(
        app.document.sorted_tasks()[app.selected_task_index].id,
        t1_id
    );

    // Navigate to Gamma and cycle status with 's'
    let gamma_pos = app
        .document
        .sorted_tasks()
        .iter()
        .position(|t| t.title == "Gamma")
        .unwrap();
    app.selected_task_index = gamma_pos;

    let initial_status = app.document.find_task(&t2_id).unwrap().status.clone();
    app.handle_key(key(KeyCode::Char('s'))).unwrap();

    // Verify ONLY Gamma changed status
    assert_ne!(
        app.document.find_task(&t2_id).unwrap().status,
        initial_status
    );
    assert_eq!(
        app.document.find_task(&t0_id).unwrap().status,
        initial_status
    );
    assert_eq!(
        app.document.find_task(&t1_id).unwrap().status,
        initial_status
    );
    assert_eq!(
        app.document.sorted_tasks()[app.selected_task_index].id,
        t2_id
    );
}

#[test]
fn test_hide_completed_quick_toggle_and_filtering() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let file_path = dir_path.join("tasks.md");
    fs::write(
        &file_path,
        "- [ ] Open 1 <!-- id: 1 -->\n- [ ] Open 2 <!-- id: 2 -->\n- [x] Done 1 <!-- id: 3 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.visible_tasks().len(), 3);
    assert!(!app.config.hide_completed);

    // 1. Press 'x' -> toggle hide completed tasks
    app.handle_key(key(KeyCode::Char('x'))).unwrap();
    assert!(app.config.hide_completed);
    assert_eq!(app.visible_tasks().len(), 2);
    assert_eq!(app.visible_tasks()[0].title, "Open 1");
    assert_eq!(app.visible_tasks()[1].title, "Open 2");

    // 2. Toggle 'Open 1' to completed with Space -> it should disappear from visible tasks
    app.handle_key(key(KeyCode::Char(' '))).unwrap();
    assert_eq!(app.visible_tasks().len(), 1);
    assert_eq!(app.visible_tasks()[0].title, "Open 2");

    // 3. Press 'x' again -> show all tasks again
    app.handle_key(key(KeyCode::Char('x'))).unwrap();
    assert!(!app.config.hide_completed);
    assert_eq!(app.visible_tasks().len(), 3);
}

#[test]
fn test_enhanced_deletion_delete_key_and_bulk_purge() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let file_path = dir_path.join("tasks.md");
    fs::write(
        &file_path,
        "- [ ] Keep 1 <!-- id: 1 -->\n- [ ] Delete me <!-- id: 2 -->\n- [x] Done 1 <!-- id: 3 -->\n- [x] Done 2 <!-- id: 4 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.document.tasks().len(), 4);

    // 1. Move to "Delete me" and press Delete key
    app.handle_key(key(KeyCode::Down)).unwrap();
    assert_eq!(
        app.visible_tasks()[app.selected_task_index].title,
        "Delete me"
    );

    app.handle_key(key(KeyCode::Delete)).unwrap();
    assert!(matches!(app.view, AppView::ConfirmDelete(_)));

    // Confirm deletion: Tab to Confirm button, Enter
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Enter)).unwrap();

    assert!(matches!(app.view, AppView::TaskList));
    assert_eq!(app.document.tasks().len(), 3);
    assert!(app.document.find_task("2").is_none());

    // 2. Press 'D' (Shift+D) to trigger bulk purge of completed tasks
    app.handle_key(key(KeyCode::Char('D'))).unwrap();
    assert!(matches!(app.view, AppView::ConfirmDelete(_)));

    // Confirm bulk purge: Tab to Confirm button, Enter
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Enter)).unwrap();

    assert!(matches!(app.view, AppView::TaskList));
    // Only "Keep 1" should remain
    assert_eq!(app.document.tasks().len(), 1);
    assert_eq!(app.document.tasks()[0].title, "Keep 1");
    assert!(!app.document.tasks()[0].completed);

    // 3. Pressing 'D' when no completed tasks exist shows notice without opening modal
    app.handle_key(key(KeyCode::Char('D'))).unwrap();
    assert!(matches!(app.view, AppView::TaskList));
}

#[test]
fn test_curated_themes_and_settings_selection() {
    use taskmage::ui::theme::{DarkTheme, LightTheme, ThemeMode};

    // Verify all 5 Dark themes
    assert_eq!(DarkTheme::ALL.len(), 5);
    for dt in DarkTheme::ALL {
        let t = dt.to_theme();
        assert_eq!(t.mode, ThemeMode::Dark);
        assert!(!t.name.is_empty());
    }

    // Verify all 5 Light themes
    assert_eq!(LightTheme::ALL.len(), 5);
    for lt in LightTheme::ALL {
        let t = lt.to_theme();
        assert_eq!(t.mode, ThemeMode::Light);
        assert!(!t.name.is_empty());
    }

    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.config.theme, ThemeMode::Dark);
    assert_eq!(app.config.dark_theme, DarkTheme::Dracula);

    // Open Settings
    app.handle_key(key(KeyCode::Char('c'))).unwrap();
    assert!(matches!(app.view, AppView::Settings(_)));

    // Tab to Theme setting (Layout -> HideCompleted -> Theme)
    app.handle_key(key(KeyCode::Tab)).unwrap();
    app.handle_key(key(KeyCode::Tab)).unwrap();

    // Select Catppuccin Mocha (number 2)
    app.handle_key(key(KeyCode::Char('2'))).unwrap();
    if let AppView::Settings(ref s) = app.view {
        assert_eq!(s.dark_theme, DarkTheme::CatppuccinMocha);
        assert_eq!(s.current_theme().name, "Catppuccin Mocha");
    }

    // Switch to Light mode ('m')
    app.handle_key(key(KeyCode::Char('m'))).unwrap();
    if let AppView::Settings(ref s) = app.view {
        assert_eq!(s.theme, ThemeMode::Light);
        assert_eq!(s.current_theme().mode, ThemeMode::Light);
    }

    // Select Nord Light (number 3 in light mode)
    app.handle_key(key(KeyCode::Char('3'))).unwrap();
    if let AppView::Settings(ref s) = app.view {
        assert_eq!(s.light_theme, LightTheme::NordLight);
        assert_eq!(s.current_theme().name, "Nord Light");
    }
}

#[test]
fn test_external_file_change_auto_reload_on_tick() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();
    let tasks_file = dir_path.join("tasks.md");

    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Task 1 @status(\"Offen\") <!-- id: t-1 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();
    assert_eq!(app.document.tasks().len(), 1);
    assert_eq!(app.document.tasks()[0].id, "t-1");

    // Modify file externally on disk
    std::thread::sleep(std::time::Duration::from_millis(15));
    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Task 1 @status(\"Offen\") <!-- id: t-1 -->\n- [ ] Task 2 @status(\"Offen\") <!-- id: t-2 -->\n",
    )
    .unwrap();

    // Fast-forward last_mtime_check so throttling passes
    app.last_mtime_check = std::time::Instant::now() - std::time::Duration::from_millis(300);

    let reloaded = app.tick().unwrap();
    assert!(reloaded, "app.tick() should reload when file changed");
    assert_eq!(app.document.tasks().len(), 2);
    assert_eq!(app.document.tasks()[1].id, "t-2");
    assert!(
        app.status_message.as_ref().unwrap().contains("extern")
            || app.status_message.as_ref().unwrap().contains("externally")
    );
}

#[test]
fn test_auto_reload_paused_during_modal() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();
    let tasks_file = dir_path.join("tasks.md");

    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Task 1 @status(\"Offen\") <!-- id: t-1 -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();

    // Open task create modal ('a')
    app.handle_key(key(KeyCode::Char('a'))).unwrap();
    assert!(matches!(app.view, AppView::TaskModal(_)));

    // Modify file on disk externally
    std::thread::sleep(std::time::Duration::from_millis(15));
    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Modified Externally <!-- id: t-mod -->\n",
    )
    .unwrap();

    app.last_mtime_check = std::time::Instant::now() - std::time::Duration::from_millis(300);

    // tick() should be paused during modal to protect user input
    let reloaded = app.tick().unwrap();
    assert!(!reloaded, "Reload must be paused during active modal");
    assert_eq!(app.document.tasks().len(), 1);
    assert_eq!(app.document.tasks()[0].id, "t-1");

    // Cancel modal with Esc
    app.handle_key(key(KeyCode::Esc)).unwrap();
    assert!(matches!(app.view, AppView::TaskList));

    // Now tick should reload
    app.last_mtime_check = std::time::Instant::now() - std::time::Duration::from_millis(300);
    let reloaded_after = app.tick().unwrap();
    assert!(reloaded_after, "Reload must resume after closing modal");
    assert_eq!(app.document.tasks()[0].id, "t-mod");
}

#[test]
fn test_manual_reload_shortcut() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();
    let tasks_file = dir_path.join("tasks.md");

    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Initial Task <!-- id: t-init -->\n",
    )
    .unwrap();

    let mut app = App::new(Some("tasks.md"), dir_path).unwrap();

    // Modify file on disk
    fs::write(
        &tasks_file,
        "# Aufgaben\n\n- [ ] Updated Task <!-- id: t-updated -->\n",
    )
    .unwrap();

    // Press 'r' for manual reload
    app.handle_key(key(KeyCode::Char('r'))).unwrap();
    assert_eq!(app.document.tasks().len(), 1);
    assert_eq!(app.document.tasks()[0].id, "t-updated");
    assert!(
        app.status_message.as_ref().unwrap().contains("neu geladen")
            || app.status_message.as_ref().unwrap().contains("reloaded")
    );
}

#[test]
fn test_render_all_views_headless() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let dir = tempdir().unwrap();
    let dir_path = dir.path().to_path_buf();

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();

    // 1. Onboarding render
    let mut app = App::new(None, dir_path).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();

    // Confirm onboarding
    if let AppView::Onboarding(ref mut state) = app.view {
        state.input = "tasks.md".to_string();
    }
    app.handle_key(key(KeyCode::Enter)).unwrap();

    // 2. TaskList (Horizontal and Vertical layouts, hide completed on/off)
    terminal.draw(|f| app.render(f)).unwrap();
    app.config.layout = taskmage::config::ListLayout::Vertical;
    terminal.draw(|f| app.render(f)).unwrap();
    app.config.hide_completed = true;
    terminal.draw(|f| app.render(f)).unwrap();

    // 3. Kanban view render
    app.active_tab = MainTab::Kanban;
    terminal.draw(|f| app.render(f)).unwrap();

    // 4. Task Modal render
    app.handle_key(key(KeyCode::Char('a'))).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    app.handle_key(key(KeyCode::Esc)).unwrap();

    // 5. Confirm Modal render (Delete task and Purge completed)
    app.handle_key(key(KeyCode::Char('d'))).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();
    app.handle_key(key(KeyCode::Esc)).unwrap();

    app.view = AppView::ConfirmDelete(taskmage::ui::confirm_modal::ConfirmModalState::new_purge(3));
    terminal.draw(|f| app.render(f)).unwrap();
    app.handle_key(key(KeyCode::Esc)).unwrap();

    // 6. Settings render (including port dialog and status dialog)
    app.handle_key(key(KeyCode::Char('c'))).unwrap();
    terminal.draw(|f| app.render(f)).unwrap();

    if let AppView::Settings(ref mut s) = app.view {
        s.open_port_dialog();
    }
    terminal.draw(|f| app.render(f)).unwrap();

    if let AppView::Settings(ref mut s) = app.view {
        s.port_dialog = None;
        s.open_add_dialog();
    }
    terminal.draw(|f| app.render(f)).unwrap();
}
