use taskmage::domain::Priority;
use taskmage::service::TaskService;
use tempfile::tempdir;

#[test]
fn test_service_initialization_in_empty_dir() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let service = TaskService::from_working_dir(None, working_dir.clone()).unwrap();

    // Check that tasks file and config were auto-provisioned
    assert!(working_dir.join("TASKS.md").exists());
    assert!(working_dir.join(".taskmage.toml").exists());

    let tasks = service.list_tasks(None, None, None, Some(true));
    assert!(!tasks.is_empty(), "Starter template should contain tasks");

    let first_id = tasks[0].id.clone();
    assert!(!first_id.is_empty());

    let fetched = service.get_task(&first_id);
    assert!(fetched.is_some());
    assert_eq!(fetched.unwrap().id, first_id);
}

#[test]
fn test_service_crud_lifecycle() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let mut service = TaskService::from_working_dir(None, working_dir.clone()).unwrap();

    // 1. Add Task
    let new_task = service
        .add_task(
            "Implement CLI test".to_string(),
            Some("In Umsetzung".to_string()),
            Some(Priority::High),
            vec!["testing".to_string(), "cli".to_string()],
            Some("2026-12-31".to_string()),
            Some("Offen".to_string()),
            Some("Important task notes".to_string()),
        )
        .unwrap();

    let task_id = new_task.id.clone();
    assert!(!task_id.is_empty());
    assert_eq!(new_task.title, "Implement CLI test");
    assert_eq!(new_task.priority, Priority::High);
    assert_eq!(new_task.status.as_str(), "In Umsetzung");
    assert_eq!(new_task.due_date.as_deref(), Some("2026-12-31"));

    // 2. Filter tasks
    let filtered_prio = service.list_tasks(None, Some(Priority::High), None, Some(true));
    assert!(filtered_prio.iter().any(|t| t.id == task_id));

    let filtered_tag = service.list_tasks(None, None, Some("testing"), Some(true));
    assert!(filtered_tag.iter().any(|t| t.id == task_id));

    // 3. Update Task
    let updated = service
        .update_task(
            &task_id,
            Some("Implement CLI test updated".to_string()),
            Some("In Test".to_string()),
            Some(Priority::Medium),
            Some(vec!["verified".to_string()]),
            Some(Some("2027-01-15".to_string())),
            Some("Updated notes".to_string()),
            None,
            None,
        )
        .unwrap();

    assert!(updated.is_some());
    let u = updated.unwrap();
    assert_eq!(u.title, "Implement CLI test updated");
    assert_eq!(u.status.as_str(), "In Test");
    assert_eq!(u.priority, Priority::Medium);
    assert_eq!(u.tags, vec!["verified"]);
    assert_eq!(u.due_date.as_deref(), Some("2027-01-15"));

    // 4. Complete Task
    let completed = service.complete_task(&task_id).unwrap();
    assert!(completed.is_some());
    let c = completed.unwrap();
    assert!(c.completed);
    assert_eq!(c.status.as_str(), &service.config.completed_status);

    // 5. Verify persistence across service reload
    let reloaded_service = TaskService::from_working_dir(None, working_dir.clone()).unwrap();
    let persisted_task = reloaded_service.get_task(&task_id).unwrap();
    assert_eq!(persisted_task.title, "Implement CLI test updated");
    assert!(persisted_task.completed);

    // 6. Delete Task
    let mut service_del = reloaded_service;
    let deleted = service_del.delete_task(&task_id).unwrap();
    assert!(deleted);
    assert!(service_del.get_task(&task_id).is_none());

    // 7. Verify deletion persisted
    let final_service = TaskService::from_working_dir(None, working_dir).unwrap();
    assert!(final_service.get_task(&task_id).is_none());
}
