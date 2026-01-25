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

use crate::app::{Focus, SearchMode};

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
            if let Event::Key(KeyEvent { kind: KeyEventKind::Press, code, modifiers, .. }) = event::read()? {
                // Handle Ctrl+C globally
                if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
                    app.quit();
                    continue;
                }

                // Handle focus-specific keys
                if app.focus == Focus::TableView {
                    match app.search_mode {
                        Some(_) => {
                            handle_key_in_search_mode(&mut app, &db, code, modifiers).await;
                            continue;
                        }
                        None => handle_key_in_table_view(&mut app, &db, code).await,
                    }
                }

                // Global navigation
                match code {
                    KeyCode::Char('t') => app.focus = Focus::TableView,
                    KeyCode::Char('r') => app.focus = Focus::DataView,
                    _ => {}
                }
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}

pub async fn handle_key_in_table_view(app: &mut App, db: &Database, code: KeyCode) {
    match code {
        KeyCode::Char('j') | KeyCode::Down => app.tables_list.state.select_next(),
        KeyCode::Char('k') | KeyCode::Up => app.tables_list.state.select_previous(),
        KeyCode::Char('/') => app.search_mode = Some(SearchMode::Table),
        KeyCode::Enter => {
            if let Some(selected_table_index) = app.tables_list.state.selected() {
                let selected_table = &app.tables_list.tables[selected_table_index];
                let column_headers = db.get_columns(selected_table).await.unwrap();
                let rows = db.get_data(selected_table).await.unwrap();
                app.table_data.column_headers = column_headers;
                app.table_data.rows = rows;
            }
        }
        _ => {}
    }
}

pub async fn handle_key_in_search_mode(app: &mut App, db: &Database, code: KeyCode, modifiers: KeyModifiers) {

    match (code, modifiers.contains(KeyModifiers::CONTROL)) {
        (KeyCode::Esc, _) => {
            app.search_mode = None;
            app.search_string = String::new();
            
        }
        (KeyCode::Backspace, _) => {
            app.search_string.pop();
            app.tables_list.state.select(Some(0));
        }
        (KeyCode::Enter, _) => {
            let filtered = app.get_filtered_tables();
            if let Some(idx) = app.tables_list.state.selected() {
                if idx < filtered.len() {
                    let table = filtered[idx].clone();

                    app.table_data.column_headers = db.get_columns(&table).await.unwrap();
                    app.table_data.rows = db.get_data(&table).await.unwrap();

                    // Find index in full list to preserve selection
                    let full_index = app.tables_list.tables.iter().position(|t| t == &table);
                    app.tables_list.state.select(full_index);

                    app.search_mode = None;
                    app.search_string = String::new();
                }
            }
        }
        (KeyCode::Char('n'), true) | (KeyCode::Down, _) => app.tables_list.state.select_next(),
        (KeyCode::Char('p'), true) | (KeyCode::Up, _) => app.tables_list.state.select_previous(),
        (KeyCode::Char(c), false) => {
            app.search_string.push(c);
            app.tables_list.state.select(Some(0));
        }
        _ => {}
    }

}