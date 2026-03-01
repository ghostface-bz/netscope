pub mod connections;
pub mod header;
pub mod help;
pub mod listeners;
pub mod scanner;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::{App, Tab};

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // tab bar
            Constraint::Min(10),  // main content
            Constraint::Length(3), // status bar
        ])
        .split(f.area());

    // Tab bar
    header::render(f, chunks[0], app);

    // Main content based on active tab
    match app.active_tab {
        Tab::Connections => connections::render(f, chunks[1], app),
        Tab::Listeners => listeners::render(f, chunks[1], app),
        Tab::Scanner => scanner::render(f, chunks[1], app),
    }

    // Status bar
    render_status_bar(f, chunks[2], app);

    // Help overlay
    if app.show_help {
        help::render(f, f.area());
    }
}

fn render_status_bar(f: &mut Frame, area: Rect, app: &App) {
    let filter_text = if app.filter_active {
        format!(" Filter: {}█", app.filter)
    } else if !app.filter.is_empty() {
        format!(" Filter: {} ", app.filter)
    } else {
        String::new()
    };

    let status = format!(
        " q:Quit | Tab:Switch | j/k:Navigate | /:Filter | s:Scan | r:Refresh | ?:Help{}",
        filter_text
    );

    let paragraph = Paragraph::new(status).block(
        Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::DarkGray)),
    );

    f.render_widget(paragraph, area);
}
