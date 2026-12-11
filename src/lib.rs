pub mod app;
pub mod cli;
pub mod config;
pub mod domain;
pub mod i18n;
pub mod mcp;
pub mod service;
pub mod storage;
pub mod ui;
pub mod web;

pub use app::{App, AppView};
pub use cli::Cli;
pub use config::{
    CONFIG_FILE_NAME, Config, DEFAULT_SERVER_PORT, DEFAULT_TASKS_FILE, ListLayout, PathResolution,
    STARTER_TEMPLATE, init_tasks_file, init_tasks_file_with_lang, resolve_tasks_path,
};
pub use domain::{Document, DocumentItem, Priority, Task, TaskStatus};
pub use i18n::{Language, LanguageChoice, Messages, detect_system_language};
pub use mcp::run_mcp_server;
pub use service::TaskService;
pub use storage::{parse, serialize};
pub use ui::{init_terminal, restore_terminal};
pub use web::{WebServerHandle, start_web_server};
