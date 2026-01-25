use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use ratatui::widgets::ListState;
use std::vec;

use crate::db::CellValue;

pub struct App {
    pub running: bool,
    pub tables_list: TableList,
    pub focus: Focus,
    pub table_data: TableData,
    pub search_mode: Option<SearchMode>,
    pub search_string: String,
    pub matcher: SkimMatcherV2,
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
            search_mode: None,
            search_string: String::new(),
            matcher: SkimMatcherV2::default(),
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

    pub fn get_filtered_tables(&self) -> Vec<String> {
        if self.search_string.is_empty() {
            return self.tables_list.tables.clone();
        }

        self.tables_list.tables
            .iter()
            .filter(|table| self.matcher.fuzzy_match(table, &self.search_string).is_some())
            .cloned()
            .collect()
    }
}
