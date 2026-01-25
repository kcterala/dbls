mod app;
mod db;
mod ui;

use std::io;

use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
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
        KeyCode::Char('j') => app.tables_list.state.select_next(),
        KeyCode::Char('k') => app.tables_list.state.select_previous(),
        KeyCode::Char('/') => app.search_mode = Some(SearchMode::Table),
        KeyCode::Enter => {
            if let Some(selected_table_index) = app.tables_list.state.selected() {
                let selected_table = &app.tables_list.filtered_tables[selected_table_index];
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
    let mut update_filter = false;

    match (code, modifiers.contains(KeyModifiers::CONTROL)) {
        (KeyCode::Esc, _) => {
            app.search_mode = None;
            app.search_string = String::new();
            update_filter = true;
        }
        (KeyCode::Backspace, _) => {
            app.search_string.pop();
            update_filter = true;
        }
        (KeyCode::Enter, _) => {
            if let Some(idx) = app.tables_list.state.selected() {
                if idx < app.tables_list.filtered_tables.len() {
                    let table = app.tables_list.filtered_tables[idx].clone();
                    app.table_data.column_headers = db.get_columns(&table).await.unwrap();
                    app.table_data.rows = db.get_data(&table).await.unwrap();
                    app.search_mode = None;
                    app.search_string = String::new();
                    update_filter = true;
                }
            }
        }
        (KeyCode::Char('n'), true) | (KeyCode::Down, _) => app.tables_list.state.select_next(),
        (KeyCode::Char('p'), true) | (KeyCode::Up, _) => app.tables_list.state.select_previous(),
        (KeyCode::Char(c), false) => {
            app.search_string.push(c);
            update_filter = true;
        }
        _ => {}
    }

    if update_filter {
        let filtered = filter_tables(&app.tables_list.tables, &app.search_string);
        app.update_filtered_tables(filtered);
    }
}

fn filter_tables(tables: &[String], search: &str) -> Vec<String> {
    if search.is_empty() {
        return tables.to_vec();
    }
    let matcher = SkimMatcherV2::default();
    let mut matches: Vec<(i64, String)> = tables
        .iter()
        .filter_map(|t| matcher.fuzzy_match(t, search).map(|score| (score, t.clone())))
        .collect();
    matches.sort_by(|a, b| b.0.cmp(&a.0));
    matches.into_iter().map(|(_, name)| name).collect()
}
