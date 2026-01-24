use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style, palette::tailwind::SLATE},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::app::{App, Focus};

const SELECTED_STYLE: Style = Style::new().bg(SLATE.c800).add_modifier(Modifier::BOLD);

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::horizontal([
        Constraint::Percentage(20),
        Constraint::Percentage(80),
    ])
    .split(area);

    let table_view = chunks[0];
    let right = chunks[1];

    let right_chunks = Layout::vertical([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .split(right);

    let query_view = right_chunks[0];
    let data_view = right_chunks[1];

    // Render tables list
    let table_items: Vec<ListItem> = app
        .tables_list.tables
        .iter()
        .map(|t| ListItem::new(t.as_str()))
        .collect();

    let tables_list = List::new(table_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(get_focus_view_style_or_default(app, Focus::TableView))
            .title("Tables").title_alignment(Alignment::Center),
        ).highlight_style(SELECTED_STYLE).highlight_symbol(">")
            .highlight_spacing(ratatui::widgets::HighlightSpacing::Always);

            
    frame.render_stateful_widget(tables_list, table_view, &mut app.tables_list.state);

    let body = Paragraph::new("Press 'q' to quit.")
        .block(
            Block::default()
            .borders(Borders::ALL)
            .border_style(get_focus_view_style_or_default(app, Focus::QueryView))
            .title("Query").title_alignment(Alignment::Center)
        );
    frame.render_widget(body, query_view);

    let rows = Paragraph::new("Rows would be coming here bruh")
        .block(
            Block::default()
            .border_style(get_focus_view_style_or_default(app, Focus::DataView))
            .borders(Borders::ALL).title("Rows").title_alignment(Alignment::Center));
    frame.render_widget(rows, data_view);
}

pub fn get_focus_view_style_or_default(app: &App, focus: Focus) -> Style {
    if app.focus == focus {
        Style::default().fg(Color::Green)
    } else {
        Style::default().fg(Color::Cyan)
    }
}