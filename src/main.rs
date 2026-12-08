use clap::Parser;
use crossterm::event::{self, Event, KeyEventKind};
use std::env;
use std::time::Duration;
use taskmage::App;
use taskmage::cli::Cli;
use taskmage::ui::terminal;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cwd = env::current_dir()?;

    // If a subcommand was specified, execute headless CLI / MCP mode
    if let Some(cmd) = cli.command {
        return taskmage::cli::execute_command(cmd, cli.file.as_deref(), cwd);
    }

    // Otherwise launch interactive TUI
    let mut app = App::new(cli.file.as_deref(), cwd)?;
    let mut terminal = terminal::init()?;

    let run_res = run_app(&mut terminal, &mut app);

    // Always restore terminal cleanly, even on error
    let restore_res = terminal::restore();

    run_res?;
    restore_res?;

    Ok(())
}

fn run_app(terminal: &mut terminal::Tui, app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    while !app.should_quit {
        app.tick()?;
        terminal.draw(|f| app.render(f))?;

        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key)?;
        }
    }
    Ok(())
}
