# TaskMage Implementation Plan

## Current Status
- **Active Phase**: Phase 16 Completed (Embedded Web Server & Single-Binary Web UI Verified)
- **Last Updated**: 2026-12-11

---

## Phase Breakdown

### Phase 0: Project Setup, Conventions & Scaffolding
- [x] Configure persistent Rust toolchain and environment variables (`/etc/sandbox-persistent.sh`)
- [x] Initialize Git repository on `main` branch
- [x] Update `AGENTS.md` with TUI architecture and strict workflow conventions
- [x] Create `ARCHITECTURE.md` with ADRs (Ratatui, Crossterm, Markdown persistence, local config)
- [x] Create `PLAN.md` for phase tracking
- [x] Initialize Cargo binary project (`cargo init --bin`)
- [x] Configure `Cargo.toml` dependencies (`ratatui`, `crossterm`, `serde`, `toml`)
- [x] Verify clean baseline build (`cargo check`, `cargo fmt --check`, `cargo clippy`)
- [x] Prompt user for Git commit approval for Phase 0

### Phase 1: Domain Model & Markdown Storage Engine
- [x] Implement domain entities (`Task`, `TaskStatus`, `Priority`, `Document`, `DocumentItem`) in `src/domain/`
- [x] Configure `uuid` and `regex` in `Cargo.toml`
- [x] Implement robust Markdown parser in `src/storage/markdown.rs`:
  - GFM task list parsing (`- [ ]`, `- [x]`)
  - Inline tags (`#tag`) and priority (`!high`, `!medium`, `!low`)
  - HTML comment IDs (`<!-- id: ... -->`)
  - Multiline indented task notes and descriptions
  - Full document preservation (headings, blank lines, paragraphs)
- [x] Implement Markdown serializer in `src/storage/markdown.rs` with automatic ID generation for new tasks
- [x] Implement document mutations (add, toggle, edit, remove task)
- [x] Write comprehensive unit tests (parsing, serialization, roundtrips, mutations)
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 1

### Phase 2: Configuration & First-Start Directory Onboarding
- [x] Implement `Config` struct (`tasks_file: String`) in `src/config/mod.rs`
- [x] Add CLI arguments parsing (`--file` / `-f`) using `clap`
- [x] Implement starter Markdown template initialization (`# Aufgaben\n\n## Offen\n...`)
- [x] Implement detection and resolution logic:
  - Check CLI flag first
  - Check `.taskmage.toml` in current working directory
  - Provide helper to initialize both config and markdown file
- [x] Write unit tests for configuration loading, defaulting, saving, and template generation
- [x] Run verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 2

### Phase 3: TUI Core, Terminal Lifecycle & State Management
- [x] Implement terminal lifecycle in `src/ui/terminal.rs`:
  - Raw mode initialization, alternate screen buffer, panic hook for clean terminal restoration
- [x] Implement application state machine in `src/app.rs`:
  - View states: `Onboarding`, `TaskList`, `TaskEditModal`, `ConfirmModal`
  - Input event handling (keyboard navigation, shortcuts)
- [x] Implement interactive First-Start Onboarding screen:
  - Input prompt for Markdown storage location and filename
  - Confirmation to initialize file and save `.taskmage.toml`
- [x] Write state machine and onboarding tests in `tests/app_test.rs`
- [x] Run verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 3

### Phase 4: Interactive UI Components & Features
- [x] Extend domain model and config for customizable workflow statuses:
  - Default generic set: `["In Planung", "Offen", "In Umsetzung", "In Test", "Erledigt"]`
  - Persistence in `.taskmage.toml` (`statuses`, `completed_status`)
  - Markdown syntax: `- [ ] Title @status("In Umsetzung")`
- [x] Implement two-pane layout in `src/ui/task_list.rs`:
  - Configurable orientation: Horizontal (side-by-side) or Vertical (stacked)
  - Left/Top pane: task list with checkboxes, status badges, tags, priority badges, scroll state
  - Right/Bottom pane: detailed task inspector (title, status, priority, section, tags, notes)
- [x] Implement Task Create / Edit Modal in `src/ui/task_modal.rs`:
  - Title input field
  - Tags input field
  - Status selector pill/dropdown based on configured statuses
  - Horizontal Priority pill/badge selector (`[ None ] [ Low ] [ Medium ] [ High ]`)
  - Section input field
  - Multiline Notes input field
  - Action buttons (`[ Speichern ]`, `[ Abbrechen ]`)
- [x] Implement Delete Confirmation Modal in `src/ui/confirm_modal.rs`
- [x] Wire up state machine actions in `src/app.rs`:
  - Add task (`a`)
  - Edit task (`e`)
  - Delete task (`d` -> confirm modal)
  - Toggle / cycle task status (`Space` / `s`)
  - Focus switching (`Tab`/`Shift-Tab`) in modals
- [x] Write tests for task modal state, field mutations, status workflow, and deletion in `tests/app_test.rs`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 4

### Phase 5: Documentation & Installation Guides
- [x] Enrich `Cargo.toml` package metadata (repository, description, license, keywords, categories)
- [x] Create comprehensive `README.md` for GitHub:
  - Overview, visual design, and core feature highlights
  - Detailed installation instructions for macOS (Homebrew, Cargo, source) and Linux
  - Quickstart guide and first-start onboarding explanation
  - CLI usage and options (`--file <path>`)
  - Full keyboard shortcuts reference table
  - Markdown storage format specification (GFM task lists, `@status`, `!priority`, `#tags`, `<!-- id -->`)
  - Configuration guide for `.taskmage.toml`
- [x] Verify build and formatting (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 5

### Phase 6: Final Verification, Polish & Release Readiness
- [x] Run complete test suite and linters across the entire workspace (`cargo fmt`, `clippy`, `test`, `build --release`)
- [x] Validate end-to-end user workflows
- [x] Tag and release v0.5.0, v0.6.0, v0.7.0, v0.7.1, v0.8.0, v0.9.0, v0.9.1, and v1.0.0
- [x] Prompt user for final Git commit

### Phase 7: Interactive Settings Area (Status & Configuration Management)
- [x] Implement `SettingsState` and UI rendering in `src/ui/settings.rs`:
  - View layout orientation setting: Horizontal (side-by-side) or Vertical (stacked)
  - List of workflow statuses with completion marker `[✓]`
  - Quick action keys: `[a]` Add, `[e]` Rename, `[d]` Delete, `[K/J]` Move up/down, `[Space]` Mark as completed
  - Sub-dialog for entering and editing status names
  - Action buttons: `[ Speichern ]` and `[ Zurück ]`
- [x] Connect `AppView::Settings` in `src/app.rs`:
  - Key `c` or `o` in main view opens Settings
  - Full keyboard control and validation
  - Save writes updated statuses and layout to `.taskmage.toml` and updates active app config
- [x] Display application version in header title across UI views
- [x] Add integration tests in `tests/app_test.rs` and `tests/config_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 7

### Phase 8: Kanban Board View & Tab Navigation
- [x] Implement `MainTab` (`List`, `Kanban`) and tab switching with keys `1` and `2` in `src/app.rs`
- [x] Implement header tab bar (`[ 1: Liste ]   [ 2: Kanban ]`) in `src/ui/task_list.rs` and `src/ui/kanban.rs`
- [x] Implement Kanban UI component in `src/ui/kanban.rs`:
  - Columns dynamically based on `config.statuses`
  - Cards rendering with title, status, priority badges, and `#tags`
  - Visual focus indicators for active column and selected card
- [x] Implement Kanban navigation and card shifting:
  - Arrow keys / `h/j/k/l`: Move focus across columns and cards
  - `Shift+←` / `Shift+→` (or `H` / `L`): Move card to previous/next status column and auto-save
  - Create (`a`), edit (`e`), delete (`d`), and toggle (`Space`) in Kanban mode
- [x] Add integration tests in `tests/app_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 8

### Phase 9: Internationalization (i18n) — German & English Support
- [x] Add `sys-locale = "0.3"` dependency for OS language detection
- [x] Implement `Language`, `LanguageChoice` (`Auto`, `De`, `En`), and message catalog in `src/i18n/mod.rs`
- [x] Update `Config` in `src/config/mod.rs`:
  - Add `language: LanguageChoice` (default: `Auto`)
  - Provide localized starter templates and default statuses based on resolved language
- [x] Update UI components with localized message strings:
  - `src/ui/onboarding.rs`
  - `src/ui/task_list.rs`
  - `src/ui/kanban.rs`
  - `src/ui/settings.rs` (including interactive language selector pills)
  - `src/ui/task_modal.rs`
  - `src/ui/confirm_modal.rs`
- [x] Update `src/app.rs` with localized status bar notifications and language switching
- [x] Write unit & integration tests for language resolution, catalog completeness, and config overrides in `tests/config_test.rs` and `tests/app_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 9

### Phase 10: Three-Tier Task Sorting & Due Date Support (@due)
- [x] Extend domain model: add `due_date: Option<String>` and `Task::sort_key(&self)` in `src/domain/task.rs`
- [x] Extend Markdown parser and serializer for `@due(YYYY-MM-DD)` in `src/storage/markdown.rs`
- [x] Implement sorting logic in `Document::sorted_tasks(&self)`:
  - 1st criterion: Status (Open tasks first, completed tasks at the bottom)
  - 2nd criterion: Priority (High > Medium > Low > None)
  - 3rd criterion: Due date (Earliest dates first, tasks without date at the end of their priority group)
- [x] Add due date input field to Task Modal (`src/ui/task_modal.rs`)
- [x] Display due date badges in Task List (`src/ui/task_list.rs`) and Kanban columns (`src/ui/kanban.rs`)
- [x] Add integration tests in `tests/markdown_test.rs` and `tests/app_test.rs` for sorting and `@due` roundtrips
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 10

### Phase 11: Reliable Task Selection & Unique ID Guarantee
- [x] Guarantee non-empty, unique IDs for all tasks in `Document` (`Document::ensure_unique_ids`, `Task::new`, `Document::add_task`)
- [x] Prevent empty ID matching in `Document::find_task`, `find_task_mut`, `toggle_task`, `update_task`, and `remove_task`
- [x] Synchronize selection cursor across List and Kanban views:
  - Cursor follows toggled task to its new position after Space toggle
  - Cursor follows status cycling (`s`)
  - Cursor follows edited or newly created tasks from modal
  - Cursor follows shifted Kanban cards (`H` / `L`)
  - Cursor stays synchronized when switching between List and Kanban views
- [x] Clamp selection indices safely in both List and Kanban views
- [x] Add integration tests in `tests/app_test.rs` validating exact targeted mutations
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 11

### Phase 12: "Hide Completed Tasks" Setting & Enhanced Task Deletion
- [x] Add `hide_completed: bool` setting to `Config` (`.taskmage.toml`, default: `false`)
- [x] Implement "Hide Completed Tasks" toggle in Settings UI (`src/ui/settings.rs`):
  - Interactive setting toggle with status badge
  - Persistent storage in `.taskmage.toml`
- [x] Support quick toggle shortcut in Task List and Kanban view (`x`) to quickly hide/show completed tasks
- [x] Filter task views based on `hide_completed`:
  - In Task List: hide tasks where `completed == true` when setting is active with indicator badge
  - In Kanban Board: hide completed cards in columns when setting is active
- [x] Enhanced task deletion features:
  - Support `Delete` key alongside `d` across views
  - Bulk deletion / purge action for all completed tasks (`D` / Shift+D) with confirmation modal
- [x] Add localized messages for new settings and deletion actions in `src/i18n/mod.rs` (DE / EN)
- [x] Add unit and integration tests in `tests/config_test.rs` and `tests/app_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 12

### Phase 13: Curated Terminal Themes for Dark & Light Mode
- [x] Extend domain theme system in `src/ui/theme.rs`:
  - Define theme identifiers and color palettes for 10 curated themes (5 Dark, 5 Light):
    - Dark: `Dracula` (default), `CatppuccinMocha`, `NordDark`, `TokyoNight`, `GruvboxDark`
    - Light: `SolarizedLight` (default), `CatppuccinLatte`, `NordLight`, `TokyoNightDay`, `GruvboxLight`
  - Implement full color palettes for each theme (primary, accent, text, text_muted, borders, status, priority, tags)
  - Ensure backwards-compatible serde deserialization (legacy `"dark"` -> Dracula, `"light"` -> Solarized Light)
- [x] Update `Config` in `src/config/mod.rs`:
  - Support configuring active theme choice for dark and light modes
  - Persist chosen theme configuration in `.taskmage.toml`
- [x] Extend Settings UI in `src/ui/settings.rs`:
  - Interactive theme selector pills for the active mode
  - Instant live preview when switching themes in settings
  - Navigation between available themes via arrows or number keys
- [x] Add localized theme names and descriptions in `src/i18n/mod.rs` (DE / EN)
- [x] Add unit and integration tests in `tests/config_test.rs` and `tests/app_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md` with theme showcase
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 13

### Phase 14: Headless CLI & MCP Agent Integration (OpenCode & Claude Code)
- [x] Add `serde_json = "1.0"` dependency in `Cargo.toml`
- [x] Implement headless `TaskService` in `src/service.rs`:
  - Auto-provisions config and `TASKS.md` in headless mode when onboarding is needed
  - Atomic CRUD operations with Markdown persistence: `list_tasks`, `get_task`, `add_task`, `update_task`, `complete_task`, `toggle_task`, `delete_task`
- [x] Implement Clap CLI Subcommands in `src/cli.rs`:
  - `taskmage list [--status] [--priority] [--tag] [--all] [--json]`
  - `taskmage get <id> [--json]`
  - `taskmage add <title> [--status] [--priority] [--tags] [--due] [--section] [--notes] [--json]`
  - `taskmage update <id> [--title] [--status] [--priority] [--tags] [--due] [--section] [--notes] [--completed] [--json]`
  - `taskmage done <id> [--json]`
  - `taskmage toggle <id> [--json]`
  - `taskmage delete <id> [--json]`
  - `taskmage mcp` (stdio server)
- [x] Implement stdio-based MCP JSON-RPC 2.0 server in `src/mcp.rs`:
  - `initialize`, `ping`, `notifications/initialized`
  - `tools/list`: Exposes `taskmage_list_tasks`, `taskmage_get_task`, `taskmage_add_task`, `taskmage_update_task`, `taskmage_complete_task`, `taskmage_delete_task` with JSON schema
  - `tools/call`: Executes actions via `TaskService` and returns structured JSON
  - `resources/list` & `resources/read`: Exposes `taskmage://tasks` Markdown resource
- [x] Configure `opencode.json` and document integration in `AGENTS.md`
- [x] Write unit & integration tests (`tests/service_test.rs`, `tests/mcp_test.rs`, `tests/cli_test.rs`)
- [x] Update `README.md` and `ARCHITECTURE.md` (ADR-010)
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 14

### Phase 15: Live External File Change Detection & Agent Setup Guide
- [x] Implement mtime tracking (`last_file_modified: Option<SystemTime>`) and throttled check (`last_mtime_check: Instant`, ~250ms) in `src/app.rs`
- [x] Implement safe document auto-reload on `app.tick()`:
  - Preserves selected task cursor by stable task ID
  - Clamps Kanban card indices safely
  - Pauses auto-reload while user is actively typing in edit modals (`TaskModal`, `Onboarding`)
  - Displays localized status notification (`⚡ Aufgaben extern aktualisiert` / `⚡ Tasks updated externally`)
- [x] Wire `app.tick()` into terminal drawing event loop in `src/main.rs`
- [x] Support manual reload shortcuts (`r` and `F5`) in List and Kanban views
- [x] Add localized messages in `src/i18n/mod.rs` (DE / EN) and update footer shortcuts
- [x] Expand `README.md` with comprehensive MCP installation and usage instructions for OpenCode and Claude Code, plus multi-terminal workflow guide
- [x] Write unit & integration tests in `tests/app_test.rs`
- [x] Update `ARCHITECTURE.md` (ADR-011)
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 15

### Phase 16: Embedded Web Server & Single-Binary Web UI
- [x] Add `tiny_http = "0.12"` dependency to `Cargo.toml`
- [x] Extend `Config` in `src/config/mod.rs` with `web_server_enabled` and `web_server_port` (default: 1337)
- [x] Add localized messages for web server settings and status in `src/i18n/mod.rs` (DE / EN)
- [x] Implement Settings UI integration in `src/ui/settings.rs` (enable toggle, port input)
- [x] Implement embedded REST API & Server engine in `src/web/`
- [x] Implement embedded Single-Page Web UI (Kanban board, List view, task modal, live sync, dark/light themes)
- [x] Add `taskmage serve [--port <PORT>]` CLI subcommand in `src/cli.rs`
- [x] Integrate background server lifecycle into `App` when enabled in settings
- [x] Display Web UI indicator badge in TUI header/status bar when server is running
- [x] Write integration tests in `tests/web_test.rs`
- [x] Update documentation (`README.md`, `ARCHITECTURE.md` ADR-012)
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 16

