use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

use crate::app::App;
use crate::network::scanner::PortStatus;

pub fn render(f: &mut Frame, area: Rect, app: &mut App) {
    let header = Row::new(vec![
        Cell::from("Port"),
        Cell::from("Status"),
        Cell::from("Service"),
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )
    .height(1);

    let rows: Vec<Row> = app
        .scan_results
        .iter()
        .map(|r| {
            let (status_str, color) = match r.status {
                PortStatus::Open => ("OPEN", Color::Green),
                PortStatus::Closed => ("CLOSED", Color::Red),
                PortStatus::Filtered => ("FILTERED", Color::Yellow),
            };

            Row::new(vec![
                Cell::from(r.port.to_string()),
                Cell::from(status_str).style(Style::default().fg(color).add_modifier(Modifier::BOLD)),
                Cell::from(r.service.clone()).style(Style::default().fg(Color::Cyan)),
            ])
        })
        .collect();

    let title = if app.scanning {
        " Port Scanner - Scanning... ".to_string()
    } else if app.scan_results.is_empty() {
        " Port Scanner - Press 's' to scan common ports ".to_string()
    } else {
        let open_count = app
            .scan_results
            .iter()
            .filter(|r| r.status == PortStatus::Open)
            .count();
        format!(
            " Port Scanner - {} ports scanned, {} open ",
            app.scan_results.len(),
            open_count
        )
    };

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Min(20),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL).title(title))
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    );

    f.render_stateful_widget(table, area, &mut app.scanner_state);
}
