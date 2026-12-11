use crate::domain::Priority;
use crate::service::TaskService;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tiny_http::{Header, Method, Response, Server, StatusCode};

pub const INDEX_HTML: &str = include_str!("assets/index.html");

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub status: Option<String>,
    pub priority: Option<Priority>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub section: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub status: Option<String>,
    pub priority: Option<Priority>,
    pub tags: Option<Vec<String>>,
    pub due_date: Option<Option<String>>,
    pub section: Option<Option<String>>,
    pub notes: Option<Option<String>>,
    pub completed: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ConfigResponse {
    pub statuses: Vec<String>,
    pub completed_status: String,
    pub hide_completed: bool,
    pub language: String,
}

#[derive(Debug, Serialize)]
pub struct PurgeResponse {
    pub purged: usize,
}

#[derive(Debug, Serialize)]
pub struct DeleteResponse {
    pub deleted: bool,
}

pub struct WebServerHandle {
    running: Arc<AtomicBool>,
    port: u16,
    thread_handle: Option<thread::JoinHandle<()>>,
}

impl WebServerHandle {
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

impl Drop for WebServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn start_web_server(
    working_dir: PathBuf,
    file_override: Option<String>,
    port: u16,
) -> Result<WebServerHandle, Box<dyn std::error::Error>> {
    let bind_addr = format!("127.0.0.1:{port}");
    let server = Server::http(&bind_addr).map_err(|e| -> Box<dyn std::error::Error> { e })?;
    let actual_port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);

    let service = TaskService::from_working_dir(file_override.as_deref(), working_dir)?;
    let service_lock = Arc::new(Mutex::new(service));
    let running = Arc::new(AtomicBool::new(true));

    let running_clone = running.clone();
    let thread_handle = thread::spawn(move || {
        while running_clone.load(Ordering::SeqCst) {
            match server.recv_timeout(Duration::from_millis(200)) {
                Ok(Some(request)) => {
                    handle_request(request, &service_lock);
                }
                Ok(None) => {}
                Err(_) => break,
            }
        }
    });

    Ok(WebServerHandle {
        running,
        port: actual_port,
        thread_handle: Some(thread_handle),
    })
}

fn handle_request(mut request: tiny_http::Request, service_lock: &Arc<Mutex<TaskService>>) {
    let method = request.method().clone();
    let raw_url = request.url().to_string();
    let (raw_path, query_str) = match raw_url.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (raw_url.as_str(), None),
    };
    let path = raw_path.trim_end_matches('/');
    let path = if path.is_empty() { "/" } else { path };

    // CORS preflight
    if method == Method::Options {
        let resp = cors_response(204, vec![]);
        let _ = request.respond(resp);
        return;
    }

    // Serve HTML
    if (method == Method::Get) && (path == "/" || path == "/index.html") {
        let resp = html_response(INDEX_HTML);
        let _ = request.respond(resp);
        return;
    }

    // Config
    if (method == Method::Get) && path == "/api/config" {
        let mut service = service_lock.lock().unwrap();
        let _ = service.reload();
        let cfg = ConfigResponse {
            statuses: service.config.statuses.clone(),
            completed_status: service.config.completed_status.clone(),
            hide_completed: service.config.hide_completed,
            language: format!("{:?}", service.config.language.resolve()),
        };
        let body = serde_json::to_string(&cfg).unwrap_or_default();
        let _ = request.respond(json_response(200, body));
        return;
    }

    // Sections
    if (method == Method::Get) && path == "/api/sections" {
        let mut service = service_lock.lock().unwrap();
        let _ = service.reload();
        let secs = service.sections();
        let body = serde_json::to_string(&secs).unwrap_or_default();
        let _ = request.respond(json_response(200, body));
        return;
    }

    // Purge completed tasks
    if (method == Method::Post) && path == "/api/tasks/purge" {
        let mut service = service_lock.lock().unwrap();
        let _ = service.reload();
        let purged = service.document.remove_completed_tasks();
        if purged > 0 {
            let _ = service.save();
        }
        let body = serde_json::to_string(&PurgeResponse { purged }).unwrap_or_default();
        let _ = request.respond(json_response(200, body));
        return;
    }

    // List tasks or Create task
    if path == "/api/tasks" {
        match method {
            Method::Get => {
                let params = parse_query(query_str);
                let status_filter = params.get("status").map(|s| s.as_str());
                let prio_filter =
                    params
                        .get("priority")
                        .and_then(|p| match p.to_lowercase().as_str() {
                            "low" => Some(Priority::Low),
                            "medium" => Some(Priority::Medium),
                            "high" => Some(Priority::High),
                            "none" => Some(Priority::None),
                            _ => None,
                        });
                let tag_filter = params.get("tag").map(|s| s.as_str());
                let show_completed = match params.get("all").map(|s| s.as_str()) {
                    Some("true") => None,
                    Some("false") => Some(false),
                    _ => {
                        let service = service_lock.lock().unwrap();
                        if service.config.hide_completed {
                            Some(false)
                        } else {
                            None
                        }
                    }
                };

                let mut service = service_lock.lock().unwrap();
                let _ = service.reload();
                let tasks =
                    service.list_tasks(status_filter, prio_filter, tag_filter, show_completed);
                let body = serde_json::to_string(&tasks).unwrap_or_default();
                let _ = request.respond(json_response(200, body));
                return;
            }
            Method::Post => {
                let mut body_str = String::new();
                if let Err(e) = request.as_reader().read_to_string(&mut body_str) {
                    let _ = request.respond(json_response(400, format!("{{\"error\":\"{}\"}}", e)));
                    return;
                }

                let req_data: CreateTaskRequest = match serde_json::from_str(&body_str) {
                    Ok(d) => d,
                    Err(e) => {
                        let _ =
                            request.respond(json_response(400, format!("{{\"error\":\"{}\"}}", e)));
                        return;
                    }
                };

                let mut service = service_lock.lock().unwrap();
                let _ = service.reload();
                match service.add_task(
                    req_data.title,
                    req_data.status,
                    req_data.priority,
                    req_data.tags,
                    req_data.due_date,
                    req_data.section,
                    req_data.notes,
                ) {
                    Ok(task) => {
                        let body = serde_json::to_string(&task).unwrap_or_default();
                        let _ = request.respond(json_response(201, body));
                    }
                    Err(e) => {
                        let _ =
                            request.respond(json_response(500, format!("{{\"error\":\"{}\"}}", e)));
                    }
                }
                return;
            }
            _ => {}
        }
    }

    // Specific task operations: /api/tasks/{id}, /api/tasks/{id}/toggle, /api/tasks/{id}/cycle
    if let Some(task_subpath) = path.strip_prefix("/api/tasks/") {
        let segments: Vec<&str> = task_subpath.split('/').collect();
        let raw_id = segments[0];
        let task_id = urlencoding_decode(raw_id);

        if segments.len() == 1 {
            match method {
                Method::Get => {
                    let mut service = service_lock.lock().unwrap();
                    let _ = service.reload();
                    if let Some(task) = service.get_task(&task_id) {
                        let body = serde_json::to_string(task).unwrap_or_default();
                        let _ = request.respond(json_response(200, body));
                    } else {
                        let _ = request.respond(json_response(
                            404,
                            "{\"error\":\"Task not found\"}".to_string(),
                        ));
                    }
                    return;
                }
                Method::Put => {
                    let mut body_str = String::new();
                    if let Err(e) = request.as_reader().read_to_string(&mut body_str) {
                        let _ =
                            request.respond(json_response(400, format!("{{\"error\":\"{}\"}}", e)));
                        return;
                    }

                    let update_data: UpdateTaskRequest = match serde_json::from_str(&body_str) {
                        Ok(d) => d,
                        Err(e) => {
                            let _ = request
                                .respond(json_response(400, format!("{{\"error\":\"{}\"}}", e)));
                            return;
                        }
                    };

                    let mut service = service_lock.lock().unwrap();
                    let _ = service.reload();
                    match service.update_task(
                        &task_id,
                        update_data.title,
                        update_data.status,
                        update_data.priority,
                        update_data.tags,
                        update_data.due_date,
                        update_data.notes.flatten(),
                        update_data.section.flatten(),
                        update_data.completed,
                    ) {
                        Ok(Some(task)) => {
                            let body = serde_json::to_string(&task).unwrap_or_default();
                            let _ = request.respond(json_response(200, body));
                        }
                        Ok(None) => {
                            let _ = request.respond(json_response(
                                404,
                                "{\"error\":\"Task not found\"}".to_string(),
                            ));
                        }
                        Err(e) => {
                            let _ = request
                                .respond(json_response(500, format!("{{\"error\":\"{}\"}}", e)));
                        }
                    }
                    return;
                }
                Method::Delete => {
                    let mut service = service_lock.lock().unwrap();
                    let _ = service.reload();
                    match service.delete_task(&task_id) {
                        Ok(true) => {
                            let body = serde_json::to_string(&DeleteResponse { deleted: true })
                                .unwrap_or_default();
                            let _ = request.respond(json_response(200, body));
                        }
                        Ok(false) => {
                            let _ = request.respond(json_response(
                                404,
                                "{\"error\":\"Task not found\"}".to_string(),
                            ));
                        }
                        Err(e) => {
                            let _ = request
                                .respond(json_response(500, format!("{{\"error\":\"{}\"}}", e)));
                        }
                    }
                    return;
                }
                _ => {}
            }
        } else if segments.len() == 2 && method == Method::Post {
            let action = segments[1];
            if action == "toggle" {
                let mut service = service_lock.lock().unwrap();
                let _ = service.reload();
                match service.toggle_task(&task_id) {
                    Ok(Some(task)) => {
                        let body = serde_json::to_string(&task).unwrap_or_default();
                        let _ = request.respond(json_response(200, body));
                    }
                    Ok(None) => {
                        let _ = request.respond(json_response(
                            404,
                            "{\"error\":\"Task not found\"}".to_string(),
                        ));
                    }
                    Err(e) => {
                        let _ =
                            request.respond(json_response(500, format!("{{\"error\":\"{}\"}}", e)));
                    }
                }
                return;
            } else if action == "cycle" {
                let mut service = service_lock.lock().unwrap();
                let _ = service.reload();

                let (current_status, statuses, completed_status) = {
                    let t = match service.get_task(&task_id) {
                        Some(task) => task,
                        None => {
                            let _ = request.respond(json_response(
                                404,
                                "{\"error\":\"Task not found\"}".to_string(),
                            ));
                            return;
                        }
                    };
                    (
                        t.status.as_str().to_string(),
                        service.config.statuses.clone(),
                        service.config.completed_status.clone(),
                    )
                };

                let next_status = if statuses.is_empty() {
                    current_status.clone()
                } else {
                    let idx = statuses
                        .iter()
                        .position(|s| s.eq_ignore_ascii_case(&current_status))
                        .unwrap_or(0);
                    let next_idx = (idx + 1) % statuses.len();
                    statuses[next_idx].clone()
                };

                let mark_completed = next_status.eq_ignore_ascii_case(&completed_status);

                match service.update_task(
                    &task_id,
                    None,
                    Some(next_status),
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(mark_completed),
                ) {
                    Ok(Some(task)) => {
                        let body = serde_json::to_string(&task).unwrap_or_default();
                        let _ = request.respond(json_response(200, body));
                    }
                    Ok(None) => {
                        let _ = request.respond(json_response(
                            404,
                            "{\"error\":\"Task not found\"}".to_string(),
                        ));
                    }
                    Err(e) => {
                        let _ =
                            request.respond(json_response(500, format!("{{\"error\":\"{}\"}}", e)));
                    }
                }
                return;
            }
        }
    }

    // 404 for any unmatched route
    let _ = request.respond(json_response(404, "{\"error\":\"Not found\"}".to_string()));
}

fn parse_query(query: Option<&str>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(q) = query {
        for part in q.split('&') {
            if let Some((k, v)) = part.split_once('=') {
                map.insert(k.to_string(), urlencoding_decode(v));
            }
        }
    }
    map
}

fn urlencoding_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                result.push(byte as char);
            }
        } else if c == '+' {
            result.push(' ');
        } else {
            result.push(c);
        }
    }
    result
}

fn json_response(status: u16, json_body: String) -> Response<Cursor<Vec<u8>>> {
    let header = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .unwrap();
    cors_response(status, json_body.into_bytes()).with_header(header)
}

fn html_response(html: &'static str) -> Response<Cursor<Vec<u8>>> {
    let header =
        Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
    cors_response(200, html.as_bytes().to_vec()).with_header(header)
}

fn cors_response(status: u16, bytes: Vec<u8>) -> Response<Cursor<Vec<u8>>> {
    let allow_origin = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap();
    let allow_methods = Header::from_bytes(
        &b"Access-Control-Allow-Methods"[..],
        &b"GET, POST, PUT, DELETE, OPTIONS"[..],
    )
    .unwrap();
    let allow_headers =
        Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap();

    let len = bytes.len();
    Response::new(
        StatusCode(status),
        vec![allow_origin, allow_methods, allow_headers],
        Cursor::new(bytes),
        Some(len),
        None,
    )
}
