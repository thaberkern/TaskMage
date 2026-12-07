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
  - `- [ ] Open task title`
  - `- [x] Completed task title`
- **Metadata**: Attributes like priority and tags are serialized cleanly (e.g. `[priority: high]` or `#tag`), while preserving human readability so files can be opened and edited with any standard Markdown editor (Obsidian, VS Code, etc.).
- **Roundtrip Fidelity**: Custom parser/serializer ensures non-task content (headers, descriptive text, comments) is preserved.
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
