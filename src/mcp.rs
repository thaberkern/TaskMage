use crate::domain::Priority;
use crate::service::TaskService;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

pub fn run_mcp_server<R: BufRead, W: Write>(
    service: &mut TaskService,
    reader: R,
    mut writer: W,
) -> std::io::Result<()> {
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(req) => req,
            Err(e) => {
                let err_resp = JsonRpcResponse {
                    jsonrpc: "2.0",
                    id: None,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32700,
                        message: format!("Parse error: {}", e),
                    }),
                };
                writeln!(writer, "{}", serde_json::to_string(&err_resp)?)?;
                writer.flush()?;
                continue;
            }
        };

        if request.method.starts_with("notifications/") {
            // Notifications do not receive responses
            continue;
        }

        let id = request.id.clone();
        let response = match handle_method(service, &request.method, request.params.as_ref()) {
            Ok(result) => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: Some(result),
                error: None,
            },
            Err((code, msg)) => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: None,
                error: Some(JsonRpcError { code, message: msg }),
            },
        };

        writeln!(writer, "{}", serde_json::to_string(&response)?)?;
        writer.flush()?;
    }

    Ok(())
}

fn handle_method(
    service: &mut TaskService,
    method: &str,
    params: Option<&Value>,
) -> Result<Value, (i32, String)> {
    match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {},
                "resources": {}
            },
            "serverInfo": {
                "name": "taskmage",
                "version": env!("CARGO_PKG_VERSION")
            }
        })),

        "ping" => Ok(json!({})),

        "tools/list" => Ok(json!({
            "tools": [
                {
                    "name": "taskmage_list_tasks",
                    "description": "List tasks from the local TaskMage markdown file (TASKS.md). Supports filtering by status, priority, and tags.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "status": {
                                "type": "string",
                                "description": "Filter by workflow status name (e.g. 'Offen', 'In Umsetzung', 'Erledigt')"
                            },
                            "priority": {
                                "type": "string",
                                "enum": ["none", "low", "medium", "high"],
                                "description": "Filter by priority level"
                            },
                            "tag": {
                                "type": "string",
                                "description": "Filter by tag name (e.g. 'bug', 'ui')"
                            },
                            "all": {
                                "type": "boolean",
                                "description": "If true, includes completed tasks. Defaults to true."
                            }
                        }
                    }
                },
                {
                    "name": "taskmage_get_task",
                    "description": "Get detailed information for a single task by its unique ID (e.g. 't-welcome').",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "id": {
                                "type": "string",
                                "description": "Unique task ID"
                            }
                        },
                        "required": ["id"]
                    }
                },
                {
                    "name": "taskmage_add_task",
                    "description": "Add a new task to TaskMage with optional status, priority, tags, due date, section heading, and notes.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "title": {
                                "type": "string",
                                "description": "Task title summary"
                            },
                            "status": {
                                "type": "string",
                                "description": "Initial workflow status (e.g. 'Offen', 'In Umsetzung'). Defaults to the first configured workflow status."
                            },
                            "priority": {
                                "type": "string",
                                "enum": ["none", "low", "medium", "high"],
                                "description": "Priority level"
                            },
                            "tags": {
                                "type": "array",
                                "items": { "type": "string" },
                                "description": "List of tags (e.g. ['frontend', 'bug'])"
                            },
                            "due_date": {
                                "type": "string",
                                "description": "Due date in YYYY-MM-DD format"
                            },
                            "section": {
                                "type": "string",
                                "description": "Optional Markdown heading/section to place the task under"
                            },
                            "notes": {
                                "type": "string",
                                "description": "Optional multiline notes or description"
                            }
                        },
                        "required": ["title"]
                    }
                },
                {
                    "name": "taskmage_update_task",
                    "description": "Update an existing task in TaskMage by ID.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "id": {
                                "type": "string",
                                "description": "Unique task ID to update"
                            },
                            "title": {
                                "type": "string",
                                "description": "Updated task title"
                            },
                            "status": {
                                "type": "string",
                                "description": "Updated workflow status"
                            },
                            "priority": {
                                "type": "string",
                                "enum": ["none", "low", "medium", "high"],
                                "description": "Updated task priority"
                            },
                            "tags": {
                                "type": "array",
                                "items": { "type": "string" },
                                "description": "Updated list of tags"
                            },
                            "due_date": {
                                "type": "string",
                                "description": "Updated due date in YYYY-MM-DD format, or empty string to remove"
                            },
                            "section": {
                                "type": "string",
                                "description": "Updated Markdown section"
                            },
                            "notes": {
                                "type": "string",
                                "description": "Updated multiline notes"
                            },
                            "completed": {
                                "type": "boolean",
                                "description": "Set task completion status"
                            }
                        },
                        "required": ["id"]
                    }
                },
                {
                    "name": "taskmage_complete_task",
                    "description": "Mark a task as completed in TaskMage and transition its status to the configured completion status.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "id": {
                                "type": "string",
                                "description": "Unique task ID"
                            }
                        },
                        "required": ["id"]
                    }
                },
                {
                    "name": "taskmage_delete_task",
                    "description": "Delete a task by ID from the Markdown document.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "id": {
                                "type": "string",
                                "description": "Unique task ID"
                            }
                        },
                        "required": ["id"]
                    }
                }
            ]
        })),

        "tools/call" => {
            let params_val = params.ok_or((-32602, "Missing params".to_string()))?;
            let tool_name = params_val
                .get("name")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing tool name".to_string()))?;
            let args = params_val.get("arguments").cloned().unwrap_or(json!({}));

            execute_tool(service, tool_name, &args)
        }

        "resources/list" => Ok(json!({
            "resources": [
                {
                    "uri": "taskmage://tasks",
                    "name": "TaskMage Tasks",
                    "description": "Current TaskMage tasks from the Markdown document",
                    "mimeType": "text/markdown"
                }
            ]
        })),

        "resources/read" => {
            let params_val = params.ok_or((-32602, "Missing params".to_string()))?;
            let uri = params_val
                .get("uri")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing uri".to_string()))?;

            if uri == "taskmage://tasks" {
                let _ = service.reload();
                let serialized = crate::storage::serialize(&service.document);
                Ok(json!({
                    "contents": [
                        {
                            "uri": uri,
                            "mimeType": "text/markdown",
                            "text": serialized
                        }
                    ]
                }))
            } else {
                Err((-32602, format!("Resource not found: {}", uri)))
            }
        }

        _ => Err((-32601, format!("Method not found: {}", method))),
    }
}

fn execute_tool(
    service: &mut TaskService,
    name: &str,
    args: &Value,
) -> Result<Value, (i32, String)> {
    let _ = service.reload();

    match name {
        "taskmage_list_tasks" => {
            let status = args.get("status").and_then(Value::as_str);
            let priority = args
                .get("priority")
                .and_then(Value::as_str)
                .and_then(Priority::from_tag);
            let tag = args.get("tag").and_then(Value::as_str);
            let all = args.get("all").and_then(Value::as_bool).unwrap_or(true);

            let tasks =
                service.list_tasks(status, priority, tag, if all { None } else { Some(false) });
            let json_str = serde_json::to_string_pretty(&tasks)
                .map_err(|e| (-32603, format!("Serialization error: {}", e)))?;

            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": json_str
                    }
                ],
                "isError": false
            }))
        }

        "taskmage_get_task" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing 'id' argument".to_string()))?;

            match service.get_task(id) {
                Some(task) => {
                    let json_str = serde_json::to_string_pretty(task)
                        .map_err(|e| (-32603, format!("Serialization error: {}", e)))?;
                    Ok(json!({
                        "content": [{ "type": "text", "text": json_str }],
                        "isError": false
                    }))
                }
                None => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Task '{}' not found", id) }],
                    "isError": true
                })),
            }
        }

        "taskmage_add_task" => {
            let title = args
                .get("title")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing 'title' argument".to_string()))?
                .to_string();

            let status = args.get("status").and_then(Value::as_str).map(String::from);
            let priority = args
                .get("priority")
                .and_then(Value::as_str)
                .and_then(Priority::from_tag);
            let tags = args
                .get("tags")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            let due_date = args
                .get("due_date")
                .and_then(Value::as_str)
                .map(String::from);
            let section = args
                .get("section")
                .and_then(Value::as_str)
                .map(String::from);
            let notes = args.get("notes").and_then(Value::as_str).map(String::from);

            match service.add_task(title, status, priority, tags, due_date, section, notes) {
                Ok(task) => {
                    let json_str = serde_json::to_string_pretty(&task)
                        .map_err(|e| (-32603, format!("Serialization error: {}", e)))?;
                    Ok(json!({
                        "content": [{ "type": "text", "text": json_str }],
                        "isError": false
                    }))
                }
                Err(e) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Failed to add task: {}", e) }],
                    "isError": true
                })),
            }
        }

        "taskmage_update_task" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing 'id' argument".to_string()))?;

            let title = args.get("title").and_then(Value::as_str).map(String::from);
            let status = args.get("status").and_then(Value::as_str).map(String::from);
            let priority = args
                .get("priority")
                .and_then(Value::as_str)
                .and_then(Priority::from_tag);
            let tags = args.get("tags").and_then(Value::as_array).map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            });
            let due_date = args.get("due_date").and_then(Value::as_str).map(|s| {
                if s.trim().is_empty() {
                    None
                } else {
                    Some(s.to_string())
                }
            });
            let section = args
                .get("section")
                .and_then(Value::as_str)
                .map(String::from);
            let notes = args.get("notes").and_then(Value::as_str).map(String::from);
            let completed = args.get("completed").and_then(Value::as_bool);

            match service.update_task(
                id, title, status, priority, tags, due_date, notes, section, completed,
            ) {
                Ok(Some(task)) => {
                    let json_str = serde_json::to_string_pretty(&task)
                        .map_err(|e| (-32603, format!("Serialization error: {}", e)))?;
                    Ok(json!({
                        "content": [{ "type": "text", "text": json_str }],
                        "isError": false
                    }))
                }
                Ok(None) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Task '{}' not found", id) }],
                    "isError": true
                })),
                Err(e) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Failed to update task: {}", e) }],
                    "isError": true
                })),
            }
        }

        "taskmage_complete_task" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing 'id' argument".to_string()))?;

            match service.complete_task(id) {
                Ok(Some(task)) => {
                    let json_str = serde_json::to_string_pretty(&task)
                        .map_err(|e| (-32603, format!("Serialization error: {}", e)))?;
                    Ok(json!({
                        "content": [{ "type": "text", "text": json_str }],
                        "isError": false
                    }))
                }
                Ok(None) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Task '{}' not found", id) }],
                    "isError": true
                })),
                Err(e) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Failed to complete task: {}", e) }],
                    "isError": true
                })),
            }
        }

        "taskmage_delete_task" => {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or((-32602, "Missing 'id' argument".to_string()))?;

            match service.delete_task(id) {
                Ok(true) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Task '{}' deleted successfully", id) }],
                    "isError": false
                })),
                Ok(false) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Task '{}' not found", id) }],
                    "isError": true
                })),
                Err(e) => Ok(json!({
                    "content": [{ "type": "text", "text": format!("Failed to delete task: {}", e) }],
                    "isError": true
                })),
            }
        }

        _ => Err((-32601, format!("Unknown tool: {}", name))),
    }
}
