use ratatui::widgets::ListState;
use std::vec;

pub struct App {
    pub running: bool,
    pub tables_list: TableList,
    pub focus: Focus,
    pub table_data: TableData,
}

#[derive(PartialEq)]
pub enum Focus {
    TableView,
    QueryView,
    DataView,
}

pub struct TableList {
    pub tables: Vec<String>,
    pub state: ListState,
}

pub struct TableData {
    pub columns_headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            focus: Focus::TableView,
            tables_list: TableList {
                tables: Vec::new(),
                state: ListState::default(),
            },
            table_data: TableData {
                columns_headers: vec!["column1".to_string(), "column2".to_string()],
                rows: vec![
                    vec!["data1".to_string(), "data2".to_string()],
                    vec!["data3".to_string(), "data4".to_string()],
                ],
            },
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_tables(&mut self, tables: Vec<String>) {
        self.tables_list.tables = tables;
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
