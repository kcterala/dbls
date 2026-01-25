use ratatui::widgets::ListState;
use std::vec;

use crate::db::CellValue;

pub struct App {
    pub running: bool,
    pub tables_list: TableList,
    pub focus: Focus,
    pub table_data: TableData,
    pub search_mode: Option<SearchMode>,
    pub search_string: String
}

#[derive(PartialEq)]
pub enum Focus {
    TableView,
    QueryView,
    DataView,
}

#[derive(PartialEq)]
pub enum SearchMode {
    Table,
}

pub struct TableList {
    pub tables: Vec<String>,
    pub filtered_tables: Vec<String>,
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
                filtered_tables: Vec::new(),
                state: ListState::default(),
            },
            table_data: TableData {
                column_headers: vec![],
                rows: vec![],
            },
            search_mode: None,
            search_string: String::new()
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_tables(&mut self, tables: Vec<String>) {
        self.tables_list.tables = tables.clone();
        self.tables_list.filtered_tables = tables;
    }

    pub fn update_filtered_tables(&mut self, filtered: Vec<String>) {
        self.tables_list.filtered_tables = filtered;
        // Reset selection if out of bounds
        if self.tables_list.filtered_tables.is_empty() {
            self.tables_list.state.select(None);
        } else {
            let current = self.tables_list.state.selected();
            if current.is_none() || current.unwrap() >= self.tables_list.filtered_tables.len() {
                self.tables_list.state.select(Some(0));
            }
        }
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
