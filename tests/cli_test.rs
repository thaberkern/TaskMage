use taskmage::cli::{Commands, execute_command};
use taskmage::service::TaskService;
use tempfile::tempdir;

#[test]
fn test_cli_subcommands_end_to_end() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    // 1. Add task via CLI
    let add_cmd = Commands::Add {
        title: "CLI integration task".to_string(),
        status: Some("In Umsetzung".to_string()),
        priority: Some(taskmage::cli::CliPriority::High),
        tags: Some(vec!["cli".to_string()]),
        due: Some("2026-12-31".to_string()),
        section: None,
        notes: Some("CLI notes".to_string()),
        json: true,
    };
    assert!(execute_command(add_cmd, None, working_dir.clone()).is_ok());

    // Verify task exists via service
    let service = TaskService::from_working_dir(None, working_dir.clone()).unwrap();
    let tasks = service.list_tasks(None, None, Some("cli"), Some(true));
    assert_eq!(tasks.len(), 1);
    let task_id = tasks[0].id.clone();

    // 2. List command
    let list_cmd = Commands::List {
        status: None,
        priority: None,
        tag: None,
        all: true,
        json: false,
    };
    assert!(execute_command(list_cmd, None, working_dir.clone()).is_ok());

    // 3. Get command
    let get_cmd = Commands::Get {
        id: task_id.clone(),
        json: true,
    };
    assert!(execute_command(get_cmd, None, working_dir.clone()).is_ok());

    // 4. Update command
    let update_cmd = Commands::Update {
        id: task_id.clone(),
        title: Some("CLI integration task updated".to_string()),
        status: None,
        priority: None,
        tags: None,
        due: None,
        section: None,
        notes: None,
        completed: None,
        json: false,
    };
    assert!(execute_command(update_cmd, None, working_dir.clone()).is_ok());

    // 5. Done command
    let done_cmd = Commands::Done {
        id: task_id.clone(),
        json: false,
    };
    assert!(execute_command(done_cmd, None, working_dir.clone()).is_ok());

    let service = TaskService::from_working_dir(None, working_dir.clone()).unwrap();
    let task = service.get_task(&task_id).unwrap();
    assert!(task.completed);
    assert_eq!(task.title, "CLI integration task updated");

    // 6. Delete command
    let delete_cmd = Commands::Delete {
        id: task_id.clone(),
        json: true,
    };
    assert!(execute_command(delete_cmd, None, working_dir.clone()).is_ok());

    let service = TaskService::from_working_dir(None, working_dir).unwrap();
    assert!(service.get_task(&task_id).is_none());
}
