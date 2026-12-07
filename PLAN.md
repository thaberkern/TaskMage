# TaskMage Implementation Plan

## Current Status
- **Active Phase**: Phase 4 (Interactive UI Components & Features)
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
- [ ] Implement main view layout:
  - Two-pane layout: Task list (left) and Task detail viewer (right)
  - Status bar showing active file and keyboard shortcuts
- [ ] Implement interactive Task List widget:
  - Visual checkboxes (`[ ]` / `[✓]`) with Space toggle
  - Priority color badges and tags
  - Scrollable list with arrow key navigation
- [ ] Implement Task Create / Edit Modal:
  - Text input fields (title, notes)
  - Dropdown / select widget for priority and status
  - Interactive Action Buttons: `[ Speichern ]` and `[ Abbrechen ]` with Tab/Enter focus
- [ ] Implement Delete confirmation modal
- [ ] Verify with tests and prompt user for Git commit

### Phase 5: Verification, Polish & Documentation
- [ ] Run full verification suite: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
- [ ] Validate end-to-end user workflows:
  - Fresh directory onboarding -> Create task -> Toggle checkbox -> Edit task -> Save -> Re-open
- [ ] Prompt user for final Git commit
