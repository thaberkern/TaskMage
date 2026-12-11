# TaskMage Architecture & Technical Decisions

## 1. System Overview

TaskMage is an interactive Terminal User Interface (TUI) application designed for intuitive, keyboard- and mouse-friendly task and todo management directly within the terminal, storing tasks natively in human-readable Markdown files.

## 2. Core Architectural Layers

The codebase follows a modular clean-architecture design:

```
┌───────────────────────────────────────────┐
│               UI Layer (TUI)              │
│   (ratatui, crossterm, widgets, popups)   │
└─────────────────────┬─────────────────────┘
                      │
┌─────────────────────▼─────────────────────┐
│             Application Layer             │
│    (App state machine, event handling)    │
└──────────────┬────────────────────────────┘
               │
      ┌────────┴────────┐
      ▼                 ▼
┌──────────────┐  ┌─────────────────────────┐
│ Domain Model │  │  Storage & Persistence  │
│  (Task,      │  │  (Markdown parser,      │
│   Priority,  │  │   serializer,           │
│   Status)    │  │   .taskmage.toml config)│
└──────────────┘  └─────────────────────────┘
```

- **Domain**: Pure business entities (`Task`, `TaskStatus`, `Priority`, `Tag`), independent of UI and storage.
- **Storage**: Markdown serialization/deserialization engine and directory configuration management.
- **Application**: Coordinates state transitions, commands (Add, Edit, Toggle, Delete, Cycle status), and active view state.
- **UI**: Renders widgets (lists, detail panels, Kanban columns, checkboxes, pills, inputs, buttons) using `ratatui` onto `crossterm` buffers.

---

## 3. Architecture Decision Records (ADRs)

### ADR-001: Language & Toolchain
- **Decision**: Rust (stable channel, 2024 edition) with Cargo.
- **Context**: Need high performance, zero-runtime overhead, reliable cross-platform terminal handling, memory safety, and strong typing.
- **Status**: Accepted.

### ADR-002: TUI Framework & Terminal Backend
- **Decision**: `ratatui` with `crossterm` backend.
- **Context**: `ratatui` provides rich terminal UI widgets (blocks, lists, layouts, popups, custom widgets) and is the actively maintained standard in the Rust ecosystem. `crossterm` provides robust cross-platform terminal raw mode and event handling (keys, resize, optional mouse).
- **Status**: Accepted.

### ADR-003: Task Persistence in Markdown Format
- **Decision**: Persist tasks directly into a `.md` Markdown file using GitHub-Flavored Markdown (GFM) task list syntax:
  - `- [ ] Open task title @status("In Progress") #tag1 #tag2 !high <!-- id: t-1 -->`
  - `- [x] Completed task title @status("Done") <!-- id: t-2 -->`
- **Metadata Details**:
  - **Status**: Standard GFM checkboxes (`- [ ]` / `- [x]`), enriched with `@status("<Status-Name>")` for granular custom workflows. Tasks without explicit `@status` default to `"Offen"` (for `- [ ]`) or `"Erledigt"` (for `- [x]`).
  - **Inline Tags**: Formatted as `#tag-name` within the task title line.
  - **Inline Priority**: Explicitly marked with `!high`, `!medium`, or `!low` (defaults to `None` if omitted).
  - **Task ID**: Stable, unique ID formatted as an invisible HTML comment at the end of the line: `<!-- id: <id> -->`.
  - **Multiline Notes**: Indented block (at least 2 spaces or tab) immediately following the task line.
- **Roundtrip Fidelity**: Headings (`#`, `##`, etc.), free paragraphs, and comments are modeled in a structured document tree to ensure non-task content and section groupings are preserved completely without data loss.
- **Status**: Accepted.

### ADR-004: Local Directory Configuration & First-Start Onboarding
- **Decision**: Store directory-specific settings in `.taskmage.toml` within the current working directory, with CLI override support.
- **Configurable Workflow Statuses**:
  - `.taskmage.toml` defines the available task statuses and completion marker:
    ```toml
    tasks_file = "TASKS.md"
    statuses = ["In Planung", "Offen", "In Umsetzung", "In Test", "Erledigt"]
    completed_status = "Erledigt"
    layout = "horizontal" # or "vertical"
    ```
  - Default generic set suggested during onboarding and modifiable in `.taskmage.toml` or the interactive Settings screen at any time.
- **Behavior**:
  - **CLI Flag Override**: Running `taskmage --file <path>` (or `-f <path>`) directly targets the specified Markdown file, bypassing or overriding `.taskmage.toml`.
  - **First-Start Detection**: When launched without a CLI flag in a directory without `.taskmage.toml`, TaskMage detects the first-start state.
  - **Onboarding Workflow**: The TUI prompts for the desired Markdown file path/name (defaulting to `TASKS.md`).
  - **Template Initialization**: If the target Markdown file does not exist, TaskMage creates it populated with a structured starter template.
  - **Config Persistence**: `.taskmage.toml` is written with `tasks_file`, status workflow pipeline, and layout mode.
  - **Subsequent Runs**: Automatically loads the configured file and settings.
- **Status**: Accepted.

### ADR-005: Interactive UI Components, Tabs & Navigation
- **Decision**: Provide modern, visually appealing TUI elements:
  - **Version in Title**: Header bars consistently display the application version (e.g. `🔮 TaskMage v1.0.0`).
  - **Tab Navigation**: Header contains tabs `[ 1: Liste ]` and `[ 2: Kanban ]` directly switchable via keys `1` and `2`.
  - **Main View Layout (Tab 1: List)**:
    - Configurable layout orientation: **Horizontal (side-by-side, 60/40)** or **Vertical (stacked)**.
    - Left/Top pane: Task list with interactive checkboxes (`[ ]` / `[✓]`), status badges, `#tags`, and priority badges.
    - Right/Bottom pane: Detailed task inspector (full title, status, priority, tags, section, ID, multiline notes).
  - **Kanban Board View (Tab 2: Kanban)**:
    - Multi-column layout where each column represents a status in the configured workflow pipeline.
    - Columns display status title and task count (e.g. `In Umsetzung (2)`).
    - Tasks are rendered as cards with title, status, priority color badge, and `#tags`.
    - Selected card and active column are visually highlighted.
    - Moving cards across columns: `Shift + ←` / `Shift + →` (or `H` / `L`) immediately transitions the task's status to the previous/next pipeline step and auto-saves to Markdown.
  - **Interactive Settings Area (`AppView::Settings`)**:
    - Dedicated full-screen settings interface accessed via `c` or `o`.
    - Layout orientation selector: toggle between horizontal (side-by-side) and vertical (stacked) views.
    - Visual management of the workflow status pipeline: add (`a`), rename (`e`), delete (`d`), reorder up/down (`K`/`J` or `Shift+Up`/`Shift+Down`), and set completion status (`Space`).
    - Immediate persistence to `.taskmage.toml`.
  - **Dedicated Footer Bar**: Every screen features a standardized, rounded footer bar clearly displaying active shortcuts and contextual status messages.
  - **Modals & Forms**:
    - **Task Add/Edit Modal**: Floating popup with text fields for Title, Tags, Section, multiline Notes; horizontal badge/pill selector for Priority (`[ None ] [ Low ] [ Medium ] [ High ]`); status selector; and interactive action buttons (`[ Speichern ]`, `[ Abbrechen ]`).
    - **Delete Confirmation Modal**: Safety prompt before removing a task.
  - **Navigation & Shortcuts**:
    - `1` / `2`: Switch between List view and Kanban board view.
    - Arrow keys (`↑`/`↓` or `k`/`j`): List / card navigation.
    - Arrow keys (`←`/`→` or `h`/`l`): Column navigation in Kanban.
    - `Shift + ←` / `Shift + →` or `H` / `L`: Move card between Kanban columns.
    - `Space`: Checkbox toggle (or select completed status in settings).
    - `s`: Cycle task status through the configured workflow steps.
    - `c` / `o`: Open / close Settings area.
    - `a`: Add new task (defaults to active column status in Kanban).
    - `e`: Edit selected task.
    - `d`: Delete selected task.
    - `Tab` / `Shift-Tab`: Move focus between form fields and buttons.
    - `Enter`: Submit form or confirm action.
    - `Esc` / `q`: Close modal / settings or quit application.
- **Status**: Accepted.

### ADR-006: Internationalization (i18n) & System Language Detection
- **Decision**: Provide native German and English localization based on system locale with in-app settings override.
- **Context**: TaskMage is used in multilingual developer environments. The UI must adapt to the user's operating system locale automatically while allowing manual configuration.
- **Architecture**:
  - `src/i18n/mod.rs` contains strongly-typed `Messages` catalog and language resolution.
  - OS locale detection via `sys-locale` with fallback to `LANG`/`LC_ALL` environment variables.
  - Configurable in `.taskmage.toml`: `language = "auto"` (default), `"de"`, or `"en"`.
  - Onboarding and file initialization dynamically create German or English starter templates and default status pipelines according to the resolved language.
- **Status**: Accepted.

### ADR-007: Three-Tier Task Sorting & Due Date Support
- **Decision**: Standardize list and Kanban board ordering across all views based on three strictly defined criteria:
  1. **Completion Status**: Open tasks first (`!is_done()`), completed tasks at the bottom (`is_done()`).
  2. **Priority**: High (`!high`) > Medium (`!medium`) > Low (`!low`) > None.
  3. **Due Date (`@due(YYYY-MM-DD)`)**: Within the same priority level, tasks with an earlier due date appear first. Tasks without a due date follow at the end of their priority group.
- **Syntax**: Persisted in Markdown via inline `@due(YYYY-MM-DD)` attribute.
- **Status**: Accepted.

### ADR-008: Hide Completed Tasks Filter & Bulk Deletion
- **Decision**: Allow filtering out completed tasks and provide bulk purge functionality:
  - **Setting**: `hide_completed: bool` in `.taskmage.toml` (default: `false`), controllable via Settings (`[c]`) and quick shortcut (`[x]`).
  - **Views**: When active, filters out completed tasks in Task List and Kanban columns with a visual indicator badge (`[👁️ Filter aktiv]`).
  - **Deletion**: Support standard `Delete` key alongside `[d]`, plus `[D]` (Shift+D) to bulk purge all completed tasks with an explicit confirmation dialog.
- **Status**: Accepted.

### ADR-009: Curated Terminal Themes for Dark & Light Mode
- **Decision**: Provide 10 popular, distinct terminal color palettes (5 Dark, 5 Light) with live preview in Settings:
  - **Dark Themes**: `Dracula` (default), `Catppuccin Mocha`, `Nord`, `Tokyo Night`, `Gruvbox Dark`.
  - **Light Themes**: `Solarized Light` (default), `Catppuccin Latte`, `Nord Light`, `Tokyo Night Day`, `Gruvbox Light`.
  - **Settings & Persistence**: Configured in `.taskmage.toml` (`dark_theme`, `light_theme`, `theme = "dark"|"light"`).
  - **Live Preview**: Settings view renders immediately using the currently selected theme.
- **Status**: Accepted.

### ADR-010: Headless CLI Subcommands & Model Context Protocol (MCP) Server
- **Decision**: Expose programmatic access to TaskMage through scriptable CLI subcommands and a stdio-based MCP JSON-RPC 2.0 server.
- **Context**: AI coding harnesses (OpenCode, Claude Code) and automation workflows require headless, machine-readable interfaces without launching ratatui terminal raw mode.
- **Architecture**:
  - `TaskService` (`src/service.rs`) encapsulates CRUD logic, automatic initialization of `TASKS.md` / `.taskmage.toml`, and Markdown serialization.
  - `clap` subcommands (`list`, `get`, `add`, `update`, `done`, `toggle`, `delete`, `mcp`) with optional `--json` flag.
  - Lightweight stdio JSON-RPC 2.0 MCP server (`src/mcp.rs`) implementing protocol version `2024-11-05`:
    - MCP Tools: `taskmage_list_tasks`, `taskmage_get_task`, `taskmage_add_task`, `taskmage_update_task`, `taskmage_complete_task`, `taskmage_delete_task`.
    - MCP Resource: `taskmage://tasks` providing full Markdown file content.
- **Status**: Accepted.

### ADR-011: Live External File Change Detection & Auto-Reload
- **Decision**: Monitor tasks file modification time (`mtime`) on event loop ticks to automatically reload externally modified Markdown content, supplemented by manual reload keys (`[r]`, `[F5]`).
- **Context**: When external processes (e.g. AI agents via MCP/CLI, git pulls, or external text editors) modify `TASKS.md`, the interactive TUI should reflect these updates live without requiring an app restart.
- **Architecture**:
  - `App` tracks `last_file_modified: Option<SystemTime>` and throttles checks via `last_mtime_check: Instant` (every ~250ms).
  - `App::tick()` queries filesystem metadata. If `mtime > last_file_modified`:
    - Auto-reload is automatically paused when active modals (`AppView::TaskModal` or `AppView::Onboarding`) are open to protect ongoing user input.
    - Otherwise, re-parses `Document` and preserves active cursor selection using task `id`.
    - Displays contextual status message (`⚡ Aufgaben extern aktualisiert` / `⚡ Tasks updated externally`).
  - Manual reload shortcut (`r` / `F5`) allows forcing an immediate reload from disk at any time.
- **Status**: Accepted.

### ADR-012: Embedded Web Server & Single-Binary Web UI
- **Decision**: Integrate a synchronous, lightweight HTTP server into the TaskMage binary to serve a full-featured, zero-dependency Web UI and REST API without external assets.
- **Context**: Users and local workflows benefit from interacting with TaskMage via a desktop web browser (e.g. for drag-and-drop Kanban, mouse interaction, or remote local device access) without installing node, npm, or web frameworks.
- **Architecture**:
  - Embedded HTTP server powered by `tiny_http` (`src/web/server.rs`):
    - Synchronous standard library threads (`std::thread`), zero async runtime overhead or tokio dependencies.
    - Controlled via `.taskmage.toml` (`server_enabled = false`, `server_port = 1337`) and TUI Settings screen.
    - Background lifecycle thread spawned on app start (or settings save) and terminated cleanly on exit.
    - Headless CLI subcommand: `taskmage serve [--port <PORT>]` to run as a dedicated local server.
  - REST API Endpoints:
    - `GET /` & `GET /index.html`: Serves embedded single-page application (`include_str!("assets/index.html")`).
    - `GET /api/tasks`: List tasks with query filtering (`status`, `priority`, `tag`, `all`).
    - `POST /api/tasks`: Create tasks.
    - `GET /api/tasks/{id}`, `PUT /api/tasks/{id}`, `DELETE /api/tasks/{id}`: Task CRUD operations.
    - `POST /api/tasks/{id}/toggle`: Toggle completion.
    - `POST /api/tasks/{id}/cycle`: Advance workflow status.
    - `POST /api/tasks/purge`: Purge completed tasks.
    - `GET /api/config`: Current workflow statuses, completed status, and settings.
    - `GET /api/sections`: Available Markdown sections.
  - Single-Page Web UI:
    - 100% self-contained HTML/CSS/JS (no external CDNs, completely offline-functional).
    - Default Kanban view with column shifts, alternative responsive List view with inspector panel.
    - Task create/edit modal with priority pills, tag badges, and due date support.
    - Automatic polling (~2s) detecting changes written by the TUI or external processes.
    - Visual badge in TUI header showing `🌐 http://127.0.0.1:<port>` when active.
- **Status**: Accepted.


