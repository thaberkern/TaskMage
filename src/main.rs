use clap::Parser;
use std::env;
use taskmage::cli::Cli;
use taskmage::config::{PathResolution, resolve_tasks_path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cwd = env::current_dir()?;

    match resolve_tasks_path(cli.file.as_deref(), &cwd)? {
        PathResolution::Resolved(path) => {
            println!(
                "TaskMage v{} - Using tasks file: {}",
                env!("CARGO_PKG_VERSION"),
                path.display()
            );
        }
        PathResolution::NeedsOnboarding => {
            println!(
                "TaskMage v{} - First start in this directory (onboarding required)",
                env!("CARGO_PKG_VERSION")
            );
        }
    }

    Ok(())
}
