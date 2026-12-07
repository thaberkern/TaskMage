use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use taskmage::App;
use taskmage::app::AppView;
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

    // Down arrow -> select task 1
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
