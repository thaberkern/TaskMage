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
