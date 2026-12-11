use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use taskmage::web::start_web_server;
use tempfile::tempdir;

fn http_request(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> (u16, HashMap<String, String>, String) {
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect failed");
    let body_str = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n{body_str}",
        body_str.len()
    );
    stream.write_all(req.as_bytes()).expect("write failed");

    let mut response = Vec::new();
    stream.read_to_end(&mut response).expect("read failed");
    let resp_str = String::from_utf8_lossy(&response).to_string();

    let (headers_part, body_part) = resp_str
        .split_once("\r\n\r\n")
        .unwrap_or((resp_str.as_str(), ""));
    let mut lines = headers_part.lines();
    let status_line = lines.next().expect("status line missing");
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .expect("status code missing")
        .parse()
        .expect("parse status code");

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }

    (status_code, headers, body_part.to_string())
}

#[test]
fn test_web_server_startup_and_static_html() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let mut handle = start_web_server(working_dir, None, 0).expect("start server");
    assert!(handle.port() > 0);
    assert!(handle.is_running());

    // 1. GET / serves HTML
    let (status, headers, body) = http_request(handle.port(), "GET", "/", None);
    assert_eq!(status, 200);
    assert!(headers.get("content-type").unwrap().contains("text/html"));
    assert!(body.contains("TaskMage Web UI"));
    assert!(body.contains("TaskMage"));
    assert!(body.contains("icon-wand"));

    // 2. GET /index.html also serves HTML
    let (status2, _, body2) = http_request(handle.port(), "GET", "/index.html", None);
    assert_eq!(status2, 200);
    assert!(body2.contains("TaskMage Web UI"));

    handle.stop();
    assert!(!handle.is_running());
}

#[test]
fn test_web_server_api_config_and_sections() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let mut handle = start_web_server(working_dir, None, 0).expect("start server");

    // GET /api/config
    let (status, headers, body) = http_request(handle.port(), "GET", "/api/config", None);
    assert_eq!(status, 200);
    assert!(
        headers
            .get("content-type")
            .unwrap()
            .contains("application/json")
    );

    let cfg_val: Value = serde_json::from_str(&body).unwrap();
    assert!(cfg_val["statuses"].is_array());
    assert!(!cfg_val["statuses"].as_array().unwrap().is_empty());
    assert!(cfg_val["completed_status"].is_string());

    // GET /api/sections
    let (sec_status, _, sec_body) = http_request(handle.port(), "GET", "/api/sections", None);
    assert_eq!(sec_status, 200);
    let secs: Vec<String> = serde_json::from_str(&sec_body).unwrap();
    assert!(secs.contains(&"Offen".to_string()) || secs.contains(&"To Do".to_string()));

    handle.stop();
}

#[test]
fn test_web_server_crud_and_lifecycle() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let mut handle = start_web_server(working_dir, None, 0).expect("start server");
    let port = handle.port();

    // 1. Initial GET /api/tasks
    let (status, _, body) = http_request(port, "GET", "/api/tasks", None);
    assert_eq!(status, 200);
    let initial_tasks: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(initial_tasks.len(), 1);
    assert_eq!(initial_tasks[0]["id"], "t-welcome");

    // 2. POST /api/tasks -> Create task
    let new_task_payload = serde_json::json!({
        "title": "Automated Web Test Task",
        "priority": "High",
        "tags": ["#web", "#integration"],
        "due_date": "2026-12-25",
        "section": "In Umsetzung",
        "notes": "Testing embedded web server CRUD."
    });

    let (post_status, _, post_body) = http_request(
        port,
        "POST",
        "/api/tasks",
        Some(&new_task_payload.to_string()),
    );
    assert_eq!(post_status, 201);
    let created: Value = serde_json::from_str(&post_body).unwrap();
    let task_id = created["id"].as_str().unwrap().to_string();
    assert_eq!(created["title"], "Automated Web Test Task");
    assert_eq!(created["priority"], "High");

    // 3. GET /api/tasks/{id}
    let (get_status, _, get_body) =
        http_request(port, "GET", &format!("/api/tasks/{task_id}"), None);
    assert_eq!(get_status, 200);
    let fetched: Value = serde_json::from_str(&get_body).unwrap();
    assert_eq!(fetched["id"], task_id.as_str());

    // 4. POST /api/tasks/{id}/cycle -> cycle status
    let (cycle_status, _, cycle_body) =
        http_request(port, "POST", &format!("/api/tasks/{task_id}/cycle"), None);
    assert_eq!(cycle_status, 200);
    let cycled: Value = serde_json::from_str(&cycle_body).unwrap();
    assert_ne!(cycled["status"], created["status"]);

    // 5. POST /api/tasks/{id}/toggle -> toggle completed
    let (toggle_status, _, toggle_body) =
        http_request(port, "POST", &format!("/api/tasks/{task_id}/toggle"), None);
    assert_eq!(toggle_status, 200);
    let toggled: Value = serde_json::from_str(&toggle_body).unwrap();
    assert_eq!(toggled["completed"], true);

    // 6. PUT /api/tasks/{id} -> update title
    let update_payload = serde_json::json!({
        "title": "Updated Task via Web API"
    });
    let (put_status, _, put_body) = http_request(
        port,
        "PUT",
        &format!("/api/tasks/{task_id}"),
        Some(&update_payload.to_string()),
    );
    assert_eq!(put_status, 200);
    let updated: Value = serde_json::from_str(&put_body).unwrap();
    assert_eq!(updated["title"], "Updated Task via Web API");

    // 7. DELETE /api/tasks/{id} -> delete task
    let (del_status, _, del_body) =
        http_request(port, "DELETE", &format!("/api/tasks/{task_id}"), None);
    assert_eq!(del_status, 200);
    let del_resp: Value = serde_json::from_str(&del_body).unwrap();
    assert_eq!(del_resp["deleted"], true);

    // 8. Verify 404 after delete
    let (not_found_status, _, _) =
        http_request(port, "GET", &format!("/api/tasks/{task_id}"), None);
    assert_eq!(not_found_status, 404);

    // 9. POST /api/tasks/purge
    let (purge_status, _, purge_body) = http_request(port, "POST", "/api/tasks/purge", None);
    assert_eq!(purge_status, 200);
    let purge_resp: Value = serde_json::from_str(&purge_body).unwrap();
    assert!(purge_resp["purged"].is_number());

    handle.stop();
}

#[test]
fn test_web_server_cors_and_filters() {
    let dir = tempdir().unwrap();
    let working_dir = dir.path().to_path_buf();

    let mut handle = start_web_server(working_dir, None, 0).expect("start server");
    let port = handle.port();

    // 1. CORS Preflight OPTIONS
    let (cors_status, cors_headers, _) = http_request(port, "OPTIONS", "/api/tasks", None);
    assert_eq!(cors_status, 204);
    assert_eq!(
        cors_headers.get("access-control-allow-origin").unwrap(),
        "*"
    );

    // 2. Create tasks with different priorities and tags
    let task1 = serde_json::json!({
        "title": "Low Priority UI",
        "priority": "Low",
        "tags": ["#frontend"]
    });
    let task2 = serde_json::json!({
        "title": "High Priority Bug",
        "priority": "High",
        "tags": ["#backend", "#bug"]
    });

    let _ = http_request(port, "POST", "/api/tasks", Some(&task1.to_string()));
    let _ = http_request(port, "POST", "/api/tasks", Some(&task2.to_string()));

    // 3. Filter by priority
    let (prio_status, _, prio_body) =
        http_request(port, "GET", "/api/tasks?priority=high&all=true", None);
    assert_eq!(prio_status, 200);
    let prio_tasks: Vec<Value> = serde_json::from_str(&prio_body).unwrap();
    assert!(prio_tasks.iter().all(|t| t["priority"] == "High"));
    assert!(prio_tasks.iter().any(|t| t["title"] == "High Priority Bug"));

    // 4. Filter by tag
    let (tag_status, _, tag_body) = http_request(port, "GET", "/api/tasks?tag=bug&all=true", None);
    assert_eq!(tag_status, 200);
    let tag_tasks: Vec<Value> = serde_json::from_str(&tag_body).unwrap();
    assert!(tag_tasks.iter().any(|t| t["title"] == "High Priority Bug"));

    handle.stop();
}
