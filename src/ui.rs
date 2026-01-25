use crate::{
    app::{App, Focus},
    ui::utils::{get_focus_view_style_or_default, get_title},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{
        Modifier, Style,
        palette::tailwind::{self, SLATE},
    },
    widgets::{Block, BorderType, Borders, Cell, List, Padding, Paragraph, Row, Table},
};

mod utils;

const SELECTED_STYLE: Style = Style::new()
    .bg(SLATE.c800)
    .fg(tailwind::YELLOW.c300)
    .add_modifier(Modifier::BOLD);

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::horizontal([Constraint::Percentage(20), Constraint::Percentage(80)])
        .horizontal_margin(2)
        .vertical_margin(1)
        .split(area);

    render_schema(frame, app, chunks[0]);

    let right = chunks[1];
    render_right_chunks(frame, app, right);
}

pub fn render_right_chunks(frame: &mut Frame, app: &mut App, right: Rect) {
    let show_query_view = app.focus == Focus::QueryView;

    let mut query_view: Option<Rect> = None;
    let mut data_view: Option<Rect> = None;

    if show_query_view {
        let right_chunks =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).split(right);

        query_view = Some(right_chunks[0]);
        data_view = Some(right_chunks[1]);
    } else {
        data_view = Some(right);
    }

    if let Some(query_area) = query_view {
        let body = Paragraph::new("Press 'q' to quit.").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(get_focus_view_style_or_default(app, Focus::QueryView))
                .title(get_title("Query"))
                .title_alignment(Alignment::Center),
        );
        frame.render_widget(body, query_area);
    }

    if let Some(data_area) = data_view {
        render_table_data(frame, app, data_area);
    }
}

pub fn render_schema(frame: &mut Frame, app: &mut App, table_area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .padding(Padding::new(1, 1, 1, 0))
        .border_style(get_focus_view_style_or_default(app, Focus::TableView))
        .title(get_title("Tables"))
        .title_alignment(Alignment::Center);

    let inner_area = block.inner(table_area);
    frame.render_widget(block, table_area);

    // Split inner area for search box (if in search mode) and list
    let (search_area, list_area) = if app.search_mode.is_some() {
        let chunks = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).split(inner_area);
        (Some(chunks[0]), chunks[1])
    } else {
        (None, inner_area)
    };

    // Render search input if in search mode
    if let Some(area) = search_area {
        let input = Paragraph::new(format!("/{}", app.search_string))
            .style(Style::default().fg(tailwind::YELLOW.c100));
        frame.render_widget(input, area);
    }

    let display_tables = if app.search_mode.is_some() {
        app.get_filtered_tables()
    } else {
        app.tables_list.tables.clone()
    };

    let tables_list = List::new(display_tables)
        .highlight_style(SELECTED_STYLE)
        .highlight_symbol("> ")
        .highlight_spacing(ratatui::widgets::HighlightSpacing::Always);

    frame.render_stateful_widget(tables_list, list_area, &mut app.tables_list.state);
}

pub fn render_table_data(frame: &mut Frame, app: &mut App, data_area: Rect) {
    let column_headers = &app.table_data.column_headers;

    let header_style = Style::default()
        .fg(tailwind::YELLOW.c300)
        .bg(tailwind::BLACK);

    let header = column_headers
        .iter()
        .map(|cell| Cell::from(cell.as_str()))
        .collect::<Row>()
        .style(header_style)
        .height(1);

    let null_style = Style::default()
        .add_modifier(Modifier::DIM)
        .add_modifier(Modifier::ITALIC);

    let rows = app.table_data.rows
        .iter()
        .enumerate()
        .map(|(i, row_data)| {
            let bg_color = match i % 2 {
                0 => tailwind::ZINC.c800,
                _ => tailwind::ZINC.c900,
            };

            row_data
                .iter()
                .map(|cell| {
                    if cell.is_null {
                        Cell::from(cell.value.as_str()).style(null_style)
                    } else {
                        Cell::from(cell.value.as_str())
                    }
                })
                .collect::<Row>()
                .style(Style::default().bg(bg_color))
                .height(1)
        });

    let column_count = column_headers.len().max(1); // avoid empty table panic

    let constraints: Vec<Constraint> =
        (0..column_count).map(|_| Constraint::Ratio(1, column_count as u32)).collect();
    let table = Table::new(rows, constraints)
        .header(header)
        .column_spacing(3)
        .row_highlight_style(SELECTED_STYLE)
        .block(
            Block::default()
                .border_type(BorderType::Double)
                .border_style(get_focus_view_style_or_default(app, Focus::DataView))
                .borders(Borders::ALL)
                .title(get_title("Rows"))
                .title_alignment(Alignment::Center),
        );

    frame.render_widget(table, data_area);
}
