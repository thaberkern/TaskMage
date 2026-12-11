use crate::domain::Priority;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "taskmage",
    version,
    about = "Interactive Terminal Task Manager with Markdown persistence"
)]
pub struct Cli {
    /// Path to the Markdown tasks file (overrides .taskmage.toml)
    #[arg(short, long, global = true)]
    pub file: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// List tasks with optional filters
    List {
        /// Filter by status name (e.g. "Offen", "In Umsetzung")
        #[arg(short, long)]
        status: Option<String>,

        /// Filter by priority (none, low, medium, high)
        #[arg(short, long)]
        priority: Option<CliPriority>,

        /// Filter by tag (e.g. "bug" or "#bug")
        #[arg(short, long)]
        tag: Option<String>,

        /// Include completed tasks (default: only open tasks unless --all is set)
        #[arg(short, long)]
        all: bool,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Get details of a specific task by ID
    Get {
        /// Task ID (e.g. "t-welcome")
        id: String,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Add a new task
    Add {
        /// Title of the task
        title: String,

        /// Workflow status (e.g. "Offen", "In Umsetzung", "To Do")
        #[arg(short, long)]
        status: Option<String>,

        /// Priority (none, low, medium, high)
        #[arg(short, long)]
        priority: Option<CliPriority>,

        /// Comma-separated list of tags (e.g. "ui,bug")
        #[arg(short, long, value_delimiter = ',')]
        tags: Option<Vec<String>>,

        /// Due date in YYYY-MM-DD format
        #[arg(short, long)]
        due: Option<String>,

        /// Target section / heading in the Markdown document
        #[arg(long)]
        section: Option<String>,

        /// Multiline notes / description
        #[arg(short, long)]
        notes: Option<String>,

        /// Output created task in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Update an existing task
    Update {
        /// Task ID to update
        id: String,

        /// New title
        #[arg(short, long)]
        title: Option<String>,

        /// New workflow status
        #[arg(short, long)]
        status: Option<String>,

        /// New priority (none, low, medium, high)
        #[arg(short, long)]
        priority: Option<CliPriority>,

        /// New comma-separated list of tags
        #[arg(short, long, value_delimiter = ',')]
        tags: Option<Vec<String>>,

        /// New due date (YYYY-MM-DD) or empty string to clear
        #[arg(short, long)]
        due: Option<String>,

        /// New target section / heading
        #[arg(long)]
        section: Option<String>,

        /// New notes
        #[arg(short, long)]
        notes: Option<String>,

        /// Mark completed (true) or open (false)
        #[arg(long)]
        completed: Option<bool>,

        /// Output updated task in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Mark a task as completed
    Done {
        /// Task ID to complete
        id: String,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Toggle task completion status
    Toggle {
        /// Task ID to toggle
        id: String,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Delete a task
    Delete {
        /// Task ID to delete
        id: String,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Start the Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio
    Mcp,

    /// Start the embedded web server and serve the Web UI
    Serve {
        /// Port to bind the web server (defaults to configured port or 1337)
        #[arg(short, long)]
        port: Option<u16>,
    },
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliPriority {
    None,
    Low,
    Medium,
    High,
}

impl From<CliPriority> for Priority {
    fn from(p: CliPriority) -> Self {
        match p {
            CliPriority::None => Priority::None,
            CliPriority::Low => Priority::Low,
            CliPriority::Medium => Priority::Medium,
            CliPriority::High => Priority::High,
        }
    }
}

/// Executes a headless CLI command.
pub fn execute_command(
    command: Commands,
    file_override: Option<&str>,
    working_dir: std::path::PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        Commands::List {
            status,
            priority,
            tag,
            all,
            json,
        } => {
            let service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            let tasks = service.list_tasks(
                status.as_deref(),
                priority.map(Into::into),
                tag.as_deref(),
                if all { None } else { Some(false) },
            );

            if json {
                println!("{}", serde_json::to_string_pretty(&tasks)?);
            } else if tasks.is_empty() {
                println!("No tasks found.");
            } else {
                for task in tasks {
                    let check = if task.completed { "[✓]" } else { "[ ]" };
                    let prio = task.priority.as_tag().unwrap_or("-");
                    let due = task.due_date.as_deref().unwrap_or("-");
                    let tags_str = if task.tags.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " {}",
                            task.tags
                                .iter()
                                .map(|t| {
                                    if t.starts_with('#') {
                                        t.clone()
                                    } else {
                                        format!("#{t}")
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    };
                    println!(
                        "{check} {:<10} | {:<12} | {:<7} | {:<10} | {}{}",
                        task.id, task.status, prio, due, task.title, tags_str
                    );
                }
            }
        }

        Commands::Get { id, json } => {
            let service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            match service.get_task(&id) {
                Some(task) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(task)?);
                    } else {
                        println!("ID:          {}", task.id);
                        println!("Title:       {}", task.title);
                        println!("Status:      {}", task.status);
                        println!("Completed:   {}", task.completed);
                        println!("Priority:    {}", task.priority.label());
                        if let Some(due) = &task.due_date {
                            println!("Due Date:    {}", due);
                        }
                        if !task.tags.is_empty() {
                            println!("Tags:        {}", task.tags.join(", "));
                        }
                        if let Some(sec) = &task.section {
                            println!("Section:     {}", sec);
                        }
                        if !task.notes.is_empty() {
                            println!("Notes:\n{}", task.notes);
                        }
                    }
                }
                None => {
                    return Err(format!("Task '{}' not found", id).into());
                }
            }
        }

        Commands::Add {
            title,
            status,
            priority,
            tags,
            due,
            section,
            notes,
            json,
        } => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            let task = service.add_task(
                title,
                status,
                priority.map(Into::into),
                tags.unwrap_or_default(),
                due,
                section,
                notes,
            )?;

            if json {
                println!("{}", serde_json::to_string_pretty(&task)?);
            } else {
                println!("Created task {} - {}", task.id, task.title);
            }
        }

        Commands::Update {
            id,
            title,
            status,
            priority,
            tags,
            due,
            section,
            notes,
            completed,
            json,
        } => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            let due_opt = due.map(|d| if d.trim().is_empty() { None } else { Some(d) });
            match service.update_task(
                &id,
                title,
                status,
                priority.map(Into::into),
                tags,
                due_opt,
                notes,
                section,
                completed,
            )? {
                Some(task) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&task)?);
                    } else {
                        println!("Updated task {} - {}", task.id, task.title);
                    }
                }
                None => {
                    return Err(format!("Task '{}' not found", id).into());
                }
            }
        }

        Commands::Done { id, json } => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            match service.complete_task(&id)? {
                Some(task) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&task)?);
                    } else {
                        println!("Completed task {} - {}", task.id, task.title);
                    }
                }
                None => {
                    return Err(format!("Task '{}' not found", id).into());
                }
            }
        }

        Commands::Toggle { id, json } => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            match service.toggle_task(&id)? {
                Some(task) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&task)?);
                    } else {
                        println!("Toggled task {} (completed: {})", task.id, task.completed);
                    }
                }
                None => {
                    return Err(format!("Task '{}' not found", id).into());
                }
            }
        }

        Commands::Delete { id, json } => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            if service.delete_task(&id)? {
                if json {
                    println!("{}", serde_json::json!({ "deleted": true, "id": id }));
                } else {
                    println!("Deleted task {}", id);
                }
            } else {
                return Err(format!("Task '{}' not found", id).into());
            }
        }

        Commands::Mcp => {
            let mut service =
                crate::service::TaskService::from_working_dir(file_override, working_dir)?;
            crate::mcp::run_mcp_server(&mut service, std::io::stdin().lock(), std::io::stdout())?;
        }

        Commands::Serve { port } => {
            let loaded_config =
                crate::config::Config::load_from_dir(&working_dir)?.unwrap_or_default();
            let effective_port = port.unwrap_or(loaded_config.server_port);
            let handle = crate::web::start_web_server(
                working_dir,
                file_override.map(|s| s.to_string()),
                effective_port,
            )?;
            println!(
                "🌐 TaskMage Web UI running at http://127.0.0.1:{}",
                handle.port()
            );
            println!("Press Ctrl+C to stop.");
            while handle.is_running() {
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }

    Ok(())
}
