use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
    ])
    .split(area);

    let title = Paragraph::new("Welcome to dbls!")
        .block(Block::default().borders(Borders::ALL).title("Header"));
    frame.render_widget(title, chunks[0]);

    let body = Paragraph::new("Press 'q' to quit.")
        .block(Block::default().borders(Borders::ALL).title("Body"));
    frame.render_widget(body, chunks[1]);
}
