# TaskMage

Interactive Terminal User Interface (TUI) console application for Task/Todo management implemented in Rust using Cargo, with Markdown file persistence.

## Environment & Toolchain

- **Rust & Cargo**: Installed via rustup at `$HOME/.cargo/bin`.
- **Persistent PATH**: Configured in `/etc/sandbox-persistent.sh` (`export PATH="$HOME/.cargo/bin:$PATH"`). If a command cannot be found in a subshell, run via `bash -l -c "<command>"`.
- **CRITICAL**: Never add shell completion scripts to `/etc/sandbox-persistent.sh`. It breaks the OpenCode Bash tool silently for all non-interactive invocations.

## Standard Verification Commands

Run verification steps in this order:
1. `cargo fmt --check` - verify formatting
2. `cargo clippy -- -D warnings` - linting and idiom checks
3. `cargo test` - run test suite

### Targeting Single Tests / Packages
- Run single test: `cargo test <test_name>`
- Run single test with stdout visible: `cargo test <test_name> -- --nocapture`
- Run tests in a specific package/module: `cargo test -p <crate_name> <module_name>::`

## Workflow & Git Conventions

- **Documentation Language**: All project documentation (`PLAN.md`, `ARCHITECTURE.md`, `README.md`, ADRs, code comments, and commit messages) MUST always be written in English.
- **Plan Maintenance (`PLAN.md`)**: Keep `PLAN.md` up-to-date at all times. Update the current phase, completed tasks, and upcoming milestones before and after implementing changes.
- **Architecture Decisions (`ARCHITECTURE.md`)**: Document and update all architectural patterns, technology selections, data formats, and UI concepts in `ARCHITECTURE.md`.
- **Commit Prompts**: After completing each implementation or plan phase, explicitly ask the user whether they want to create a Git commit before proceeding to the next phase.
- **Git State**: Inspect `git status` and `git diff` before committing; only stage intended files.

## Operational & Sandbox Quirks

- **Interactive TUI in Sandbox**: TUI applications run directly in the terminal via crossterm raw mode. Tests should target non-interactive unit/logic functions; mock or headless backends can be used for UI verification if needed.
- **Proxy & Git**: Outbound traffic routes through `gateway.docker.internal:3128`. GitHub remote `origin` uses SSH (`git@github.com:thaberkern/TaskMage.git`) via `~/.ssh/id_rsa`.

## Agent Integration (OpenCode & Claude Code)

AI coding agents can interact with TaskMage in the local project workspace in two primary ways:

1. **MCP (Model Context Protocol)**:
   - Configured in `opencode.json` or Claude Code (`claude mcp add taskmage -- taskmage mcp`).
   - Dedicated tools:
     - `taskmage_list_tasks(status?, priority?, tag?, all?)`: Lists current tasks as structured JSON.
     - `taskmage_get_task(id)`: Retrieves a specific task with all metadata and notes.
     - `taskmage_add_task(title, status?, priority?, tags?, due_date?, section?, notes?)`: Creates a task and persists to Markdown.
     - `taskmage_update_task(id, ...)`: Updates attributes of a task.
     - `taskmage_complete_task(id)`: Marks task as completed.
     - `taskmage_delete_task(id)`: Removes task from the document.
   - Resource `taskmage://tasks`: Provides full Markdown content of the current task file.

2. **Headless CLI**:
   - Run directly via shell tools:
     - `cargo run --quiet -- list --json` (or `taskmage list --json`)
     - `cargo run --quiet -- add "New task" --priority high --json`
     - `cargo run --quiet -- done <id> --json`
     - `cargo run --quiet -- update <id> --status "In Umsetzung" --json`

