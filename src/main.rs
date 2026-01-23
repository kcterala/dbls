mod app;
mod db;
mod ui;

use std::io;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::*;

use app::App;
use db::Database;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to MySQL database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://myuser:mypassword@localhost:3306/mydb".to_string());

    let db = Database::connect(&database_url).await?;
    let tables = db.get_tables().await?;

    // Setup terminal
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    // Create app state
    let mut app = App::new();
    app.set_tables(tables);

    // Main loop
    while app.running {
        terminal.draw(|frame| ui::render(frame, &app))?;

        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    app.quit();
                }

                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('t') {
                    app.focus = app::Focus::TableView
                }

                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('Q') {
                    app.focus = app::Focus::DataView
                }

                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('d') {
                    app.focus = app::Focus::DataView
                }
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}
