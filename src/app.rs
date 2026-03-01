use ratatui::widgets::TableState;

use crate::network::connections::{self, ConnectionInfo};
use crate::network::scanner::{self, ScanResult};
use crate::network::services::ServiceMap;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Connections,
    Listeners,
    Scanner,
}

impl Tab {
    pub fn next(self) -> Self {
        match self {
            Tab::Connections => Tab::Listeners,
            Tab::Listeners => Tab::Scanner,
            Tab::Scanner => Tab::Connections,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Tab::Connections => Tab::Scanner,
            Tab::Listeners => Tab::Connections,
            Tab::Scanner => Tab::Listeners,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tab::Connections => "Connections",
            Tab::Listeners => "Listeners",
            Tab::Scanner => "Port Scanner",
        }
    }
}

pub struct App {
    pub running: bool,
    pub active_tab: Tab,
    pub connections: Vec<ConnectionInfo>,
    pub listeners: Vec<ConnectionInfo>,
    pub scan_results: Vec<ScanResult>,
    pub scanning: bool,
    pub connections_state: TableState,
    pub listeners_state: TableState,
    pub scanner_state: TableState,
    pub filter: String,
    pub filter_active: bool,
    pub show_help: bool,
    pub service_map: ServiceMap,
}

impl App {
    pub fn new() -> Self {
        let service_map = ServiceMap::new();
        let mut app = Self {
            running: true,
            active_tab: Tab::Connections,
            connections: Vec::new(),
            listeners: Vec::new(),
            scan_results: Vec::new(),
            scanning: false,
            connections_state: TableState::default(),
            listeners_state: TableState::default(),
            scanner_state: TableState::default(),
            filter: String::new(),
            filter_active: false,
            show_help: false,
            service_map,
        };
        app.refresh_connections();
        app
    }

    pub fn refresh_connections(&mut self) {
        let all = connections::fetch_connections();
        self.listeners = all
            .iter()
            .filter(|c| c.state == "LISTEN")
            .cloned()
            .collect();
        self.connections = all;
    }

    pub fn filtered_connections(&self) -> Vec<&ConnectionInfo> {
        if self.filter.is_empty() {
            self.connections.iter().collect()
        } else {
            let f = self.filter.to_lowercase();
            self.connections
                .iter()
                .filter(|c| {
                    c.process_name.to_lowercase().contains(&f)
                        || c.protocol.to_lowercase().contains(&f)
                        || c.state.to_lowercase().contains(&f)
                        || c.local_port.to_string().contains(&f)
                        || self
                            .service_map
                            .lookup(c.local_port)
                            .to_lowercase()
                            .contains(&f)
                })
                .collect()
        }
    }

    pub fn filtered_listeners(&self) -> Vec<&ConnectionInfo> {
        if self.filter.is_empty() {
            self.listeners.iter().collect()
        } else {
            let f = self.filter.to_lowercase();
            self.listeners
                .iter()
                .filter(|c| {
                    c.process_name.to_lowercase().contains(&f)
                        || c.local_port.to_string().contains(&f)
                        || self
                            .service_map
                            .lookup(c.local_port)
                            .to_lowercase()
                            .contains(&f)
                })
                .collect()
        }
    }

    pub fn run_scan(&mut self) {
        self.scanning = true;
        let svc = &self.service_map;
        self.scan_results = scanner::scan_common_ports(&|port| svc.lookup(port).to_string());
        self.scanning = false;
    }

    pub fn active_table_state(&mut self) -> &mut TableState {
        match self.active_tab {
            Tab::Connections => &mut self.connections_state,
            Tab::Listeners => &mut self.listeners_state,
            Tab::Scanner => &mut self.scanner_state,
        }
    }

    pub fn active_list_len(&self) -> usize {
        match self.active_tab {
            Tab::Connections => self.filtered_connections().len(),
            Tab::Listeners => self.filtered_listeners().len(),
            Tab::Scanner => self.scan_results.len(),
        }
    }

    pub fn select_next(&mut self) {
        let len = self.active_list_len();
        if len == 0 {
            return;
        }
        let state = self.active_table_state();
        let i = match state.selected() {
            Some(i) => {
                if i >= len - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        state.select(Some(i));
    }

    pub fn select_prev(&mut self) {
        let len = self.active_list_len();
        if len == 0 {
            return;
        }
        let state = self.active_table_state();
        let i = match state.selected() {
            Some(i) => {
                if i == 0 {
                    len - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        state.select(Some(i));
    }
}
