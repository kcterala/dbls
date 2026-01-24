use ratatui::{
    style::{Color, Style, Stylize},
    text::{Line, Span},
};

use crate::app::{App, Focus};

pub fn get_focus_view_style_or_default(app: &App, focus: Focus) -> Style {
    if app.focus == focus {
        Style::default().fg(Color::Green).bold()
    } else {
        Style::default().fg(Color::LightGreen).dim()
    }
}

pub fn get_title(title: &str) -> Line<'_> {
    let title = Line::from(vec![
        Span::raw(" "),
        Span::styled(title, Style::default().bold()),
        Span::raw(" "),
    ]);

    title
}
