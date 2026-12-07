# TaskMage

Backend service implemented in Rust using Cargo.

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

- **Commit Prompts**: After completing each implementation or plan phase, explicitly ask the user whether they want to create a Git commit before proceeding.
- **Git State**: Inspect `git status` and `git diff` before committing; only stage intended files.

## Operational & Sandbox Quirks

- **Network binding**: Any network service or HTTP API must bind to `0.0.0.0` (IPv4) or `::` (IPv6), never `127.0.0.1`. Ports bound solely to loopback are unreachable by the host port forwarder.
- **Port publishing**: To access services from the host, user publishes the port via:
  `sbx port publish opencode-taskmage <host_port>:<container_port>`
- **Proxy**: Outbound traffic routes through `gateway.docker.internal:3128`. HTTPS Git operations are credential-injected automatically by the proxy; do not configure local Git auth tokens or run `gh auth login`.
