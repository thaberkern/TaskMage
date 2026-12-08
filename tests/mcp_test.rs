use serde_json::{Value, json};
use std::io::Cursor;
use taskmage::mcp::run_mcp_server;
use taskmage::service::TaskService;
use tempfile::tempdir;

fn send_mcp_request(service: &mut TaskService, request: Value) -> Value {
    let input = format!("{}\n", serde_json::to_string(&request).unwrap());
    let reader = Cursor::new(input.into_bytes());
    let mut output = Vec::new();

    run_mcp_server(service, reader, &mut output).unwrap();

    let output_str = String::from_utf8(output).unwrap();
    let line = output_str
        .lines()
        .find(|l| !l.trim().is_empty())
        .expect("Expected JSON response line");

    serde_json::from_str(line).unwrap()
}

#[test]
fn test_mcp_initialize_and_ping() {
    let dir = tempdir().unwrap();
    let mut service = TaskService::from_working_dir(None, dir.path().to_path_buf()).unwrap();

    // Initialize
    let init_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {}
            }
        }),
    );

    assert_eq!(init_resp["id"], 1);
    assert_eq!(init_resp["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "taskmage");

    // Ping
    let ping_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "ping"
        }),
    );
    assert_eq!(ping_resp["id"], 2);
    assert!(ping_resp["result"].is_object());
}

#[test]
fn test_mcp_tools_list() {
    let dir = tempdir().unwrap();
    let mut service = TaskService::from_working_dir(None, dir.path().to_path_buf()).unwrap();

    let resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/list"
        }),
    );

    let tools = resp["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();

    assert!(names.contains(&"taskmage_list_tasks"));
    assert!(names.contains(&"taskmage_get_task"));
    assert!(names.contains(&"taskmage_add_task"));
    assert!(names.contains(&"taskmage_update_task"));
    assert!(names.contains(&"taskmage_complete_task"));
    assert!(names.contains(&"taskmage_delete_task"));
}

#[test]
fn test_mcp_tool_execution_lifecycle() {
    let dir = tempdir().unwrap();
    let mut service = TaskService::from_working_dir(None, dir.path().to_path_buf()).unwrap();

    // 1. Add Task
    let add_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "taskmage_add_task",
                "arguments": {
                    "title": "MCP Agent Task",
                    "status": "In Umsetzung",
                    "priority": "high",
                    "tags": ["mcp", "agent"],
                    "due_date": "2026-12-31"
                }
            }
        }),
    );

    assert_eq!(add_resp["result"]["isError"], false);
    let added_text = add_resp["result"]["content"][0]["text"].as_str().unwrap();
    let added_json: Value = serde_json::from_str(added_text).unwrap();
    let task_id = added_json["id"].as_str().unwrap().to_string();
    assert!(!task_id.is_empty());
    assert_eq!(added_json["title"], "MCP Agent Task");

    // 2. Get Task
    let get_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "name": "taskmage_get_task",
                "arguments": { "id": task_id }
            }
        }),
    );
    assert_eq!(get_resp["result"]["isError"], false);

    // 3. Complete Task
    let complete_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": {
                "name": "taskmage_complete_task",
                "arguments": { "id": task_id }
            }
        }),
    );
    assert_eq!(complete_resp["result"]["isError"], false);
    let completed_json: Value = serde_json::from_str(
        complete_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(completed_json["completed"], true);

    // 4. Delete Task
    let delete_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 13,
            "method": "tools/call",
            "params": {
                "name": "taskmage_delete_task",
                "arguments": { "id": task_id }
            }
        }),
    );
    assert_eq!(delete_resp["result"]["isError"], false);
}

#[test]
fn test_mcp_resources() {
    let dir = tempdir().unwrap();
    let mut service = TaskService::from_working_dir(None, dir.path().to_path_buf()).unwrap();

    let list_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 20,
            "method": "resources/list"
        }),
    );
    let resources = list_resp["result"]["resources"].as_array().unwrap();
    assert_eq!(resources[0]["uri"], "taskmage://tasks");

    let read_resp = send_mcp_request(
        &mut service,
        json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "resources/read",
            "params": {
                "uri": "taskmage://tasks"
            }
        }),
    );
    assert_eq!(
        read_resp["result"]["contents"][0]["uri"],
        "taskmage://tasks"
    );
    let content = read_resp["result"]["contents"][0]["text"].as_str().unwrap();
    assert!(content.contains("# "));
}
