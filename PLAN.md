# TaskMage Implementation Plan

## Current Status
- **Active Phase**: Phase 8 (Kanban Board View & Tab Navigation)
- **Last Updated**: 2026-12-07

---

## Phase Breakdown

### Phase 0: Project Setup, Conventions & Scaffolding
- [x] Configure persistent Rust toolchain and environment variables (`/etc/sandbox-persistent.sh`)
- [x] Initialize Git repository on `main` branch
- [x] Update `AGENTS.md` with TUI architecture and strict workflow conventions
- [x] Create `ARCHITECTURE.md` with ADRs (Ratatui, Crossterm, Markdown persistence, local config)
- [x] Create `PLAN.md` for phase tracking
- [x] Initialize Cargo binary project (`cargo init --bin`)
- [x] Configure `Cargo.toml` dependencies (`ratatui`, `crossterm`, `serde`, `toml`, `chrono`)
- [x] Verify clean baseline build (`cargo check`, `cargo fmt --check`, `cargo clippy`)
- [x] Ask user for Git commit approval for Phase 0

### Phase 1: Domain Model & Markdown Storage Engine
- [x] Implement domain entities (`Task`, `TaskStatus`, `Priority`, `Document`, `DocumentItem`) in `src/domain/`
- [x] Configure `uuid` and `regex` in `Cargo.toml`
- [x] Implement robust Markdown parser in `src/storage/markdown.rs`:
  - GFM task list parsing (`- [ ]`, `- [x]`)
  - Inline tags (`#tag`) and priority (`!high`, `!medium`, `!low`)
  - HTML comment IDs (`<!-- id: ... -->`)
  - Multiline indented task notes/descriptions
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
  - Check `.taskmage.toml` in current directory
  - Provide helper to initialize both config and markdown file
- [x] Write unit tests for configuration loading, defaulting, saving, and template generation
- [x] Run verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 2

### Phase 3: TUI Core, Terminal Lifecycle & State Management
- [x] Implement terminal lifecycle in `src/ui/terminal.rs`:
  - Raw mode initialization, alternate screen buffer, panic hook for terminal restoration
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
- [x] Implement two-pane 60/40 layout in `src/ui/task_list.rs`:
  - 60% Left pane: task list with checkboxes, status tags, tags, priority badges, scroll state
  - 40% Right pane: detailed task inspector (title, status, priority, section, tags, notes)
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

### Phase 5: Dokumentation & Installationsanleitungen
- [x] Enrich `Cargo.toml` package metadata (repository, description)
- [x] Create comprehensive `README.md` for GitHub:
  - Overview, visual design, and core feature highlights
  - Detailed installation instructions for macOS and Linux (Cargo & source build)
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
- [x] Prompt user for final Git commit

### Phase 7: Interaktiver Settings-Bereich (Status- & Konfigurations-Management)
- [x] Implement `SettingsState` and UI rendering in `src/ui/settings.rs`:
  - List of workflow statuses with completion marker `[✓]`
  - Quick action keys: `[a]` Add, `[e]` Rename, `[d]` Delete, `[K/J]` Move up/down, `[Space]` Mark as completed
  - Sub-dialog for entering/editing status names
  - Action buttons: `[ Speichern ]` and `[ Zurück ]`
- [x] Connect `AppView::Settings` in `src/app.rs`:
  - Key `c` or `o` in main view opens Settings
  - Full keyboard control and validation
  - Save writes updated statuses to `.taskmage.toml` and updates active app config
- [x] Display application version in header title across UI views
- [x] Add integration tests in `tests/app_test.rs`
- [x] Update `README.md` and `ARCHITECTURE.md`
- [x] Run full verification suite (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`)
- [x] Prompt user for Git commit approval for Phase 7

### Phase 8: Kanban-Board-Ansicht & Tab-Navigation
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
