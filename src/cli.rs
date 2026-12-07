use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "taskmage",
    version,
    about = "Interactive Terminal Task Manager with Markdown persistence"
)]
pub struct Cli {
    /// Path to the Markdown tasks file (overrides .taskmage.toml)
    #[arg(short, long)]
    pub file: Option<String>,
}
