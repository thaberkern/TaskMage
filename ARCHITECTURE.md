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
- **Application**: Coordinates state transitions, commands (Add, Edit, Toggle, Delete), and current view state.
- **UI**: Renders widgets (lists, checkboxes, dropdowns, input fields, buttons) using `ratatui` onto `crossterm` buffers.

---

## 3. Architecture Decision Records (ADRs)

### ADR-001: Language & Toolchain
- **Decision**: Rust (stable channel, 2024 edition) with Cargo.
- **Context**: Need high performance, zero-runtime overhead, reliable cross-platform terminal handling, memory safety, and strong typing.
- **Status**: Accepted.

### ADR-002: TUI Framework & Terminal Backend
- **Decision**: `ratatui` with `crossterm` backend.
- **Context**: `ratatui` provides rich terminal UI widgets (blocks, lists, tables, layouts, popups, custom widgets) and is the actively maintained standard in the Rust ecosystem. `crossterm` provides robust cross-platform terminal raw mode and event handling (keys, resize, optional mouse).
- **Status**: Accepted.

### ADR-003: Task Persistence in Markdown Format
- **Decision**: Persist tasks directly into a `.md` Markdown file using GitHub-Flavored Markdown (GFM) task list syntax:
  - `- [ ] Open task title #tag1 #tag2 !high <!-- id: t-1 -->`
  - `- [x] Completed task title <!-- id: t-2 -->`
- **Metadata Details**:
  - **Status**: `- [ ]` (Open) and `- [x]` / `- [X]` (Done).
  - **Inline Tags**: Formatted as `#tag-name` within the task title line.
  - **Inline Priority**: Explicitly marked with `!high`, `!medium`, or `!low` (defaults to `None` if omitted).
  - **Task ID**: Stable, unique ID formatted as an invisible HTML comment at the end of the line: `<!-- id: <id> -->`.
  - **Multiline Notes**: Indented block (at least 2 spaces or tab) immediately following the task line.
- **Roundtrip Fidelity**: Headings (`#`, `##`, etc.), free paragraphs, and comments are modeled in a structured document tree to ensure non-task content and section groupings are preserved completely without data loss.
- **Status**: Accepted.

### ADR-004: Local Directory Configuration & First-Start Onboarding
- **Decision**: Store directory-specific settings in `.taskmage.toml` within the current working directory.
- **Behavior**:
  - When TaskMage is launched in a directory without `.taskmage.toml`, it enters **Onboarding Mode**.
  - The TUI displays an interactive modal asking the user for the storage location and file name (defaulting to `TASKS.md` in the current directory).
  - Upon user confirmation, it initializes the file (if not yet existing) and writes `.taskmage.toml`.
  - On subsequent launches, TaskMage reads `.taskmage.toml` and directly loads the configured Markdown file.
- **Status**: Accepted.

### ADR-005: Interactive UI Components & Navigation
- **Decision**: Provide visual, modern UI elements:
  - **Checkboxes**: Visual toggles (`[ ]` / `[✓]`) with spacebar toggle.
  - **Color Highlights**: Priority badges (Red for High, Yellow for Medium, Blue/Gray for Low), Status indicators.
  - **Modals & Forms**: Popups for creating/editing tasks with text input fields, dropdown select menus for priority/status, and interactive buttons (`[ Speichern ]`, `[ Abbrechen ]`).
  - **Navigation**: Arrow keys and `Tab`/`Shift-Tab` for moving focus across buttons and fields; single-key shortcuts (`a` for Add, `e` for Edit, `d` for Delete, `q` for Quit).
- **Status**: Accepted.
