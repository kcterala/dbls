use ratatui::widgets::ListState;
use std::vec;

use crate::db::CellValue;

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
    pub column_headers: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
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
                column_headers: vec![],
                rows: vec![],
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
