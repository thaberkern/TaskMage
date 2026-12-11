# 🔮 TaskMage

> Modern, intuitive Terminal User Interface (TUI) for task and todo management in Rust — powered by native Markdown file persistence.

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![Ratatui](https://img.shields.io/badge/TUI-Ratatui_0.29-blue.svg)](https://ratatui.rs/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](#license)

---

## Table of Contents

- [About TaskMage](#about-taskmage)
- [Features](#features)
- [Installation](#installation)
  - [Quick Install via Cargo (Cross-Platform)](#-quick-install-via-cargo-cross-platform)
  - [macOS](#macos)
  - [Linux](#linux)
- [Quickstart](#quickstart)
- [Keyboard Controls & Shortcuts](#keyboard-controls--shortcuts)
- [Markdown Storage Format](#markdown-storage-format)
- [Configuration (.taskmage.toml)](#configuration-taskmagetoml)
- [License](#license)

---

## About TaskMage

**TaskMage** combines the speed and minimalism of terminal workflows with the visual comfort of modern user interfaces. Tasks are stored directly in **human-readable Markdown files** (`.md`) adhering to the GitHub-Flavored Markdown (GFM) standard. Your tasks remain fully readable and editable in any standard text editor, note-taking app (such as Obsidian, Logseq, or VS Code), and version controlled in Git.

### Terminal User Interface Preview

```text
┌─ 🔮 TaskMage v0.9.1 • [ 1: Liste ] [ 2: Kanban ] • TASKS.md ───────────────────────┐
│ Aufgaben (3)                            │ Details                               │
│▶ [ ] Build feature @status("In Umse...  │ Title:     Build feature              │
│      #backend !high <!-- id: t-1 -->    │ Status:    [ ] In Umsetzung           │
│  [ ] Write documentation #docs !low     │ Priority:  High (!high)               │
│  [✓] Initial setup #setup               │ Tags:      #backend                   │
│                                         │ Notes:     Multi-line description     │
└─────────────────────────────────────────┴───────────────────────────────────────┘
 ⌨️ [a] Add  [e] Edit  [d] Delete  [Space] Toggle  [s] Status  [c] Settings  [q] Quit
```

---

## Features

- 🖥️ **Flexible Dual-Pane TUI Layout**:
  - Configurable orientation: **Side-by-side (Horizontal 60/40)** or **Stacked (Vertical)**.
  - Left/Top: Scrollable task list with interactive checkboxes (`[ ]` / `[✓]`), status badges, tags, and priority color pills.
  - Right/Bottom: Full task inspector showing title, status, priority, section, ID, and multiline notes.
- 📊 **Interactive Kanban Board View**:
  - Dynamic multi-column board built directly from your configured status pipeline.
  - Seamless tab switching between List view and Kanban board with keys `1` and `2`.
  - Shift cards instantly between status columns using `Shift + ←` / `Shift + →` (or `H` / `L`) with immediate auto-save.
- 🎯 **Deterministic Three-Tier Task Sorting**:
  - **1st Criterion**: Status (all open tasks first, completed tasks at the bottom).
  - **2nd Criterion**: Priority (`High` > `Medium` > `Low` > `None`).
  - **3rd Criterion**: Due date (earliest due dates first, tasks without deadlines at the end of their priority group).
- 📅 **Due Dates & Deadlines**:
  - Optional `@due(YYYY-MM-DD)` attribute with visual `📅 YYYY-MM-DD` badges in the list view and Kanban cards.
- 🎨 **10 Curated Terminal Themes**:
  - **Dark Mode**: Dracula (default), Catppuccin Mocha, Nord, Tokyo Night, Gruvbox Dark.
  - **Light Mode**: Solarized Light (default), Catppuccin Latte, Nord Light, Tokyo Night Day, Gruvbox Light.
  - Instant live preview when switching themes in Settings.
- 👁️ **Hide Completed Tasks Filter (`x`)**:
  - Quick toggle to hide or show completed tasks instantly across List and Kanban views.
  - Configurable default in `.taskmage.toml`.
- 🗑️ **Enhanced Deletion & Bulk Purge (`D`)**:
  - Delete individual tasks with `d` or `Delete` key.
  - Bulk purge (`D` / Shift+D) to delete all completed tasks with safety confirmation.
- 🔄 **Customizable Workflow Statuses**:
  - Supports custom pipelines: `In Planung` → `Offen` → `In Umsetzung` → `In Test` → `Erledigt` (or `Planned` → `To Do` → `In Progress` → `In Review` → `Done`).
  - Fully reorderable and editable in the interactive Settings screen or `.taskmage.toml`.
- 🌐 **Multilingual Support (German & English)**:
  - Automatically detects your OS system language (`de` or `en`) with in-app Settings override.
  - Dynamically initializes German or English starter templates and default status pipelines on first run.
- ⚙️ **Interactive Settings Screen (`c` / `o`)**:
  - Manage your status pipeline: add (`a`), rename (`e`), delete (`d`), and reorder (`K`/`J` or `Shift+↑`/`Shift+↓`).
  - Toggle between horizontal and vertical list layouts with a single keypress.
  - Select your custom completion status (`Space`).
- 🏷️ **Priorities & Tags**:
  - Color-coded badges for priorities (`!high`, `!medium`, `!low`).
  - Colorized `#tags` for easy categorization.
- 📝 **Rich Form Modals**:
  - Create (`a`) and edit (`e`) tasks with dedicated input fields, priority selector pills, status selectors, and action buttons (`[ Speichern ]`, `[ Abbrechen ]`).
  - Safety confirmation modal before deleting tasks (`d`).
- 📁 **Automatic First-Start Onboarding**:
  - Prompts for storage location and filename on first run (default: `TASKS.md`) and creates a starter template.
- ⚡ **CLI Override**:
  - `taskmage --file <path>` (or `-f <path>`) directly opens any target Markdown file.

---

## Installation

### 🚀 Quick Install via Cargo (Cross-Platform)

If you have [Rust & Cargo](https://www.rust-lang.org/) installed, install TaskMage with a single command on **macOS & Linux**:

```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

The executable `taskmage` is installed to `$HOME/.cargo/bin/taskmage` and is immediately ready to run.

---

### Prerequisites (if Rust is not yet installed)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

---

### macOS

#### Option A: Homebrew Tap (Recommended)
```bash
brew tap thaberkern/tap
brew trust thaberkern/tap   # One-time confirmation if prompted by Homebrew
brew install taskmage
```

#### Option B: Direct Cargo Installation
```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

#### Option C: Build from Source
```bash
# Clone repository
git clone https://github.com/thaberkern/TaskMage.git
cd TaskMage

# Build release binary
cargo build --release

# Run or copy to PATH
./target/release/taskmage --version
cp ./target/release/taskmage /usr/local/bin/  # optional
```

> **Note for macOS users**: Use a terminal with UTF-8 support (such as Terminal.app, iTerm2, or Ghostty) for clean rendering of Unicode symbols (`✓`, `▶`).

---

### Linux

#### Option A: Direct Cargo Installation
```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

#### Option B: Build from Source
Prerequisites on Debian / Ubuntu:
```bash
sudo apt update && sudo apt install -y build-essential git
```
On Fedora:
```bash
sudo dnf groupinstall "Development Tools" && sudo dnf install -y git
```

Build and install:
```bash
git clone https://github.com/thaberkern/TaskMage.git
cd TaskMage
cargo build --release

# Copy to user local bin
mkdir -p ~/.local/bin
cp ./target/release/taskmage ~/.local/bin/
```
Ensure `~/.local/bin` is in your `PATH`.

---

## Quickstart

1. **Install TaskMage**:
   ```bash
   cargo install --git https://github.com/thaberkern/TaskMage.git
   ```

2. **Navigate to your project or notes directory**:
   ```bash
   cd ~/my-project
   ```

3. **Launch TaskMage**:
   ```bash
   taskmage
   ```

4. **First Run**: If no configuration exists in the directory, the onboarding dialog appears. Press `[Enter]` to create and load `TASKS.md`.

5. **Open a custom file**:
   ```bash
   taskmage --file ~/notes/todo.md
   # or with short flag:
   taskmage -f custom.md
   ```

---

## Keyboard Controls & Shortcuts

### Main View (List & Kanban Mode)

| Key | Action |
| :--- | :--- |
| `1` | Switch to **List View** |
| `2` | Switch to **Kanban Board** |
| `↑` / `k` | Select previous task / card |
| `↓` / `j` | Select next task / card |
| `Space` | Toggle task completion (`[ ]` ↔ `[✓]`) |
| `s` | Cycle task status to next workflow step |
| `x` | **Quick toggle**: Hide/show completed tasks |
| `r` / `F5` | **Reload tasks** from disk (manual reload) |
| `d` / `Delete` | **Delete task** (opens confirmation modal) |
| `D` (Shift+D) | **Purge completed tasks** (bulk deletion with confirmation) |
| `c` / `o` | Open **Settings** (themes, status pipeline & layout) |
| `a` | **Add task** (pre-selects column status in Kanban) |
| `e` | **Edit task** (opens modal) |
| `q` / `Esc` | Quit TaskMage |

### Kanban Board Specifics (`[2]`)

| Key | Action |
| :--- | :--- |
| `←` / `h` | Move focus to left status column |
| `→` / `l` | Move focus to right status column |
| `Shift + ←` / `H` | **Shift card to previous column** (updates status & saves) |
| `Shift + →` / `L` | **Shift card to next column** (updates status & saves) |

### Settings Screen (`[c]`)

| Key | Action |
| :--- | :--- |
| `Tab` / `Shift+Tab` | Navigate settings sections (Layout, Hide Done, Themes, Language, Web Server, Statuses, Save, Back) |
| `1` / `2` / `Space` | Toggle layout (Horizontal vs. Vertical), Hide Completed, or Web Server (On/Off) |
| `p` / `e` | In Web Server setting: Configure port (1 - 65535) |
| `Space` / `m` | In Theme setting: Toggle Dark Mode ↔ Light Mode |
| `1` .. `5` / `←`/`→` | In Theme setting: Select curated color palette with **instant live preview** |
| `↑` / `k` / `↓` / `j` | Select status in pipeline |
| `Shift + ↑` / `K` | Move status up in workflow pipeline |
| `Shift + ↓` / `J` | Move status down in workflow pipeline |
| `Space` | In Status list: Set selected status as **Completion Status [✓]** |
| `a` | Add new status |
| `e` / `Enter` | Rename selected status |
| `d` | Remove status (minimum of 2 protected) |
| `Enter` | Save settings (or edit status) |
| `Esc` / `q` / `c` | Return to task view |
| `Enter` | Save settings (or edit status) |
| `Esc` / `q` / `c` | Return to task view |

### In Modals & Forms (Create & Edit)

| Key | Action |
| :--- | :--- |
| `Tab` | Move focus to next field / button |
| `Shift + Tab` | Move focus to previous field |
| `←` / `→` | Select status or priority |
| `Space` | Toggle status/priority or activate focused button |
| `Enter` | Save form and return |
| `Esc` | Cancel without saving |

---

## Markdown Storage Format

TaskMage stores tasks natively using standard GitHub-Flavored Markdown:

```markdown
# Aufgaben

## Backlog
- [ ] Implement TUI layout @due(2026-12-31) @status("In Umsetzung") #ui #design !high <!-- id: t-1 -->
  Multi-line notes and descriptions are stored here.
  Any indented text is preserved as detailed notes.
- [x] Complete project scaffolding @status("Erledigt") <!-- id: t-2 -->
```

- **Checkbox**: `- [ ]` (open) or `- [x]` (completed).
- **Due Date Attribute**: `@due(YYYY-MM-DD)` defines task deadlines and acts as the 3rd sorting criterion.
- **Status Attribute**: `@status("Status-Name")` tracks custom workflow stages.
- **Tags**: `#tag-name` embedded inline in the task line.
- **Priority**: `!high`, `!medium`, or `!low` (defaults to none if omitted).
- **Unique ID**: `<!-- id: <id> -->` formatted as an invisible HTML comment at the end of the line.
- **Notes**: Indented lines directly underneath the task item.
- **Preservation**: All Markdown headings (`#`, `##`), blank lines, and commentary are preserved without data loss.

---

## Configuration (.taskmage.toml)

Onboarding creates `.taskmage.toml` in your working directory:

```toml
# Relative or absolute path to the Markdown tasks file
tasks_file = "TASKS.md"

# Customizable workflow status pipeline
statuses = [
    "In Planung",
    "Offen",
    "In Umsetzung",
    "In Test",
    "Erledigt"
]

# Which status is considered fully completed
completed_status = "Erledigt"

# View layout orientation: "horizontal" (side-by-side) or "vertical" (stacked)
layout = "horizontal"

# Language: "auto" (detect OS locale), "de" (German), or "en" (English)
language = "auto"

# Theme mode: "dark" or "light"
theme = "dark"

# Curated palette for dark mode: "dracula", "catppuccin-mocha", "nord", "tokyo-night", "gruvbox-dark"
dark_theme = "dracula"

# Curated palette for light mode: "solarized-light", "catppuccin-latte", "nord-light", "tokyo-night-day", "gruvbox-light"
light_theme = "solarized-light"

# Whether completed tasks should be hidden by default
hide_completed = false

# Embedded Web Server (disabled by default, standard port 1337)
server_enabled = false
server_port = 1337
```

You can customize this configuration directly or interactively through the in-app Settings screen (`c`).

---

## Headless CLI & AI Agent Integration (OpenCode & Claude Code)

TaskMage is built to work seamlessly with modern AI coding assistants (such as **OpenCode** and **Claude Code**) as well as shell scripts and CI pipelines.

### 1. Headless CLI Subcommands

Invoke TaskMage without subcommands to launch the interactive TUI, or pass subcommands for direct headless operations. Add `--json` to any command for machine-readable output:

```bash
# List tasks (optionally filter by status, priority, or tags)
taskmage list
taskmage list --status "In Umsetzung" --priority high
taskmage list --all --json

# Get detailed info for a single task
taskmage get t-welcome
taskmage get t-welcome --json

# Add a new task
taskmage add "Implement user authentication" --status "Offen" --priority high --tags auth,backend --due 2026-12-31

# Update an existing task
taskmage update t-12345678 --status "In Umsetzung" --priority medium

# Mark a task as completed or toggle status
taskmage done t-12345678
taskmage toggle t-12345678

# Delete a task
taskmage delete t-12345678

# Run standalone embedded web server
taskmage serve
taskmage serve --port 8080
```

---

## Embedded Web Server & Web UI

TaskMage includes an integrated, zero-dependency local web server and Single-Page Web application embedded directly into the binary.

### Key Highlights
- **Single-Binary Zero Dependencies**: No separate files, Node.js, npm, or external CDNs required. Works 100% offline.
- **TUI & Headless Activation**:
  - Automatically starts in a background thread when enabled in Settings (`[c]`) or `.taskmage.toml` (`server_enabled = true`).
  - Or run standalone in terminal via `taskmage serve [--port 1337]`.
- **Live Bidirectional Sync**:
  - The Web UI automatically polls (~2s) for filesystem updates.
  - The TUI automatically monitors file `mtime` and reloads external modifications in real-time.
- **Full Feature Parity with TUI**:
  - **Kanban Board** with card column shifting and drag-and-drop workflow.
  - **List View** with interactive task details inspector.
  - Full task creation and editing modal (priority, due dates, `#tags`, section, notes).
  - Quick filter for hiding completed tasks (`[x]`) and full-text search.
  - Single-click toggle (`[ ]` / `[✓]`), cycle status, delete, and bulk purge.
  - Dark Mode and Light Mode support matching TaskMage's terminal palettes.

### REST API Endpoints

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/` | Serves embedded Single-Page Web UI |
| `GET` | `/api/tasks` | List tasks (supports `?status=`, `?priority=`, `?tag=`, `?all=`) |
| `POST` | `/api/tasks` | Create new task from JSON |
| `GET` | `/api/tasks/:id` | Get details of a single task |
| `PUT` | `/api/tasks/:id` | Update task fields |
| `POST` | `/api/tasks/:id/toggle` | Toggle task completion |
| `POST` | `/api/tasks/:id/cycle` | Cycle task to next status |
| `DELETE` | `/api/tasks/:id` | Delete task |
| `POST` | `/api/tasks/purge` | Purge all completed tasks |
| `GET` | `/api/config` | Get current workflow statuses and configuration |
| `GET` | `/api/sections` | Get document sections / headings |

### 2. Model Context Protocol (MCP) Integration

TaskMage features a built-in stdio-based **MCP server** (`taskmage mcp`) following the official JSON-RPC 2.0 protocol (`2024-11-05`). It allows coding agents like **OpenCode** and **Claude Code** to seamlessly inspect, add, update, and manage tasks natively without shell escaping or regex fragility.

#### Prerequisites: Global Installation
To make `taskmage` accessible across any directory or repository for AI agents, ensure `taskmage` is installed in your `$PATH`:
```bash
# Via Homebrew (macOS)
brew tap thaberkern/tap && brew install taskmage

# Or via Cargo
cargo install --git https://github.com/thaberkern/TaskMage.git
```

#### OpenCode Setup & Configuration

##### Project-level Configuration (`opencode.json`)
Add the `taskmage` MCP server to `opencode.json` in your project root:
```json
{
  "mcp": {
    "servers": {
      "taskmage": {
        "command": ["taskmage", "mcp"],
        "type": "local"
      }
    }
  }
}
```

##### Global Configuration (`~/.config/opencode/config.json`)
To enable TaskMage across all workspaces in OpenCode, add the server to your user configuration:
```json
{
  "mcp": {
    "servers": {
      "taskmage": {
        "command": ["taskmage", "mcp"],
        "type": "local"
      }
    }
  }
}
```

#### Claude Code Setup & Configuration
Register TaskMage directly into Claude Code using the CLI:
```bash
# Add TaskMage as local MCP server
claude mcp add taskmage -- taskmage mcp

# Verify registration
claude mcp list
```

#### Available MCP Tools
- `taskmage_list_tasks(status?, priority?, tag?, all?)`: Lists current tasks with structured JSON metadata.
- `taskmage_get_task(id)`: Retrieves a specific task with all attributes, section headings, and notes.
- `taskmage_add_task(title, status?, priority?, tags?, due_date?, section?, notes?)`: Creates a new task and writes it directly to `TASKS.md`.
- `taskmage_update_task(id, ...)`: Updates task attributes (title, status, priority, tags, due date, notes, completed).
- `taskmage_complete_task(id)`: Marks a task as completed and sets the status to your configured completion status.
- `taskmage_delete_task(id)`: Removes a task from the Markdown document.
- **MCP Resource**: `taskmage://tasks` exposes the complete Markdown task file as context.

#### Example Agent Interactions (Natural Language Prompts)
Once configured, you can simply instruct OpenCode or Claude Code naturally:
- *"Which tasks are currently open in TaskMage?"*
- *"Create a high priority task 'Refactor storage module' with tags #refactor #storage and due date 2026-12-31"*
- *"Mark the refactoring task as completed"*
- *"Show me the details and notes for task `t-welcome`"*

### 3. Live Multi-Terminal Workflow (TUI + AI Agent)

TaskMage includes **live file change detection and auto-reload**:
- Keep the interactive TaskMage TUI open in one terminal window or tmux pane.
- Work with OpenCode or Claude Code in another window.
- Whenever the AI agent adds, updates, or checks off tasks via MCP or CLI, the TaskMage TUI automatically detects the file changes on disk (every ~250ms) and **refreshes the screen in real-time**.
- Cursor positions and active selections are safely preserved across reloads.
- If you are currently typing in an edit modal, auto-reload automatically pauses until the modal is closed to protect your active input from being overwritten.
- You can also trigger an immediate manual reload at any time by pressing `[r]` or `[F5]`.

---

## License

This project is licensed under the [MIT License](LICENSE-MIT).
