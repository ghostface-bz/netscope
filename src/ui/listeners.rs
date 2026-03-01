use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

use crate::app::App;

pub fn render(f: &mut Frame, area: Rect, app: &mut App) {
    let filtered = app.filtered_listeners();

    let header = Row::new(vec![
        Cell::from("Proto"),
        Cell::from("Port"),
        Cell::from("Address"),
        Cell::from("PID"),
        Cell::from("Process"),
        Cell::from("Service"),
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )
    .height(1);

    let rows: Vec<Row> = filtered
        .iter()
        .map(|c| {
            let pid_str = c
                .pid
                .map(|p| p.to_string())
                .unwrap_or_else(|| "-".to_string());
            let service = app.service_map.lookup(c.local_port).to_string();

            Row::new(vec![
                Cell::from(c.protocol.clone())
                    .style(Style::default().fg(Color::Cyan)),
                Cell::from(c.local_port.to_string())
                    .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Cell::from(c.local_addr.to_string()),
                Cell::from(pid_str),
                Cell::from(c.process_name.clone())
                    .style(Style::default().fg(Color::Magenta)),
                Cell::from(service)
                    .style(Style::default().fg(Color::Yellow)),
            ])
        })
        .collect();

    let filter_info = if app.filter.is_empty() {
        String::new()
    } else {
        format!(" [filter: {}]", app.filter)
    };

    let table = Table::new(
        rows,
        [
            Constraint::Length(6),
            Constraint::Length(8),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Min(18),
            Constraint::Length(14),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " Listening Ports ({}) {filter_info}",
                filtered.len()
            )),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    );

    f.render_stateful_widget(table, area, &mut app.listeners_state);
}
