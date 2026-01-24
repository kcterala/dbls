mod app;
mod db;
mod ui;

use std::io;

use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::prelude::*;

use app::App;
use db::Database;

use crate::app::Focus;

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
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if app.focus == Focus::TableView {
                    handle_key_in_table_view(&mut app, &db, key).await;
                }

                if key.kind == KeyEventKind::Press
                    && key.code == KeyCode::Char('c')
                    && key.modifiers.contains(KeyModifiers::CONTROL)
                {
                    app.quit();
                }

                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('t') {
                    app.focus = app::Focus::TableView
                }

                // TODO: Hiding query view for now.
                // if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                //     match app.focus {
                //         Focus::QueryView => app.focus = Focus::DataView,
                //         _ => app.focus = Focus::QueryView,
                //     }
                // }

                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('r') {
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

pub async fn handle_key_in_table_view(app: &mut App, db: &Database, key: KeyEvent) {
    if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('j') {
        app.tables_list.state.select_next();
    }

    if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('k') {
        app.tables_list.state.select_previous();
    }

    if key.kind == KeyEventKind::Press && key.code == KeyCode::Enter {
        let selected_table_index = app.tables_list.state.selected().unwrap();
        let selected_table = &app.tables_list.tables[selected_table_index];
        let column_headers = db.get_columns(&selected_table).await.unwrap();
        let rows = db.get_data(&selected_table).await.unwrap();
        app.table_data.columns_headers = column_headers;
        app.table_data.rows = rows;
    }
}
