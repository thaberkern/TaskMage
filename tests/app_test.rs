use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use taskmage::App;
use taskmage::app::AppView;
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
    assert_eq!(
        app.document.tasks()[0].title,
        "Erste Aufgabe in TaskMage ausprobieren"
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
    assert!(app.document.find_task("2").unwrap().status.is_done());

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
    assert_eq!(created.tags, vec!["core", "tui"]);

    // 2. Press 'e' to edit the task
    app.handle_key(key(KeyCode::Char('e'))).unwrap();
    assert!(matches!(app.view, AppView::TaskModal(_)));

    if let AppView::TaskModal(ref mut form) = app.view {
        assert_eq!(form.title, "Build feature");
        form.title = "Build feature v2".to_string();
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

    // Verify written to disk
    let disk = fs::read_to_string(&file_path).unwrap();
    assert!(disk.contains("Build feature v2"));
    assert!(disk.contains("@status(\"In Test\")"));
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
