use ratatui::{
    layout::Constraint,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

use crate::app::App;

pub fn render(f: &mut Frame, area: ratatui::layout::Rect, app: &mut App) {
    let filtered = app.filtered_connections();

    let header = Row::new(vec![
        Cell::from("Proto"),
        Cell::from("Local Address"),
        Cell::from("Remote Address"),
        Cell::from("State"),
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
            let state_color = match c.state.as_str() {
                "ESTABLISHED" => Color::Green,
                "LISTEN" => Color::Cyan,
                "TIME_WAIT" | "CLOSE_WAIT" => Color::Yellow,
                "CLOSED" => Color::Red,
                "SYN_SENT" | "SYN_RECV" => Color::Magenta,
                _ => Color::DarkGray,
            };

            let local = format!("{}:{}", c.local_addr, c.local_port);
            let remote = match (c.remote_addr, c.remote_port) {
                (Some(addr), Some(port)) => format!("{addr}:{port}"),
                _ => "-".to_string(),
            };
            let pid_str = c
                .pid
                .map(|p| p.to_string())
                .unwrap_or_else(|| "-".to_string());
            let service = app.service_map.lookup(c.local_port).to_string();

            Row::new(vec![
                Cell::from(c.protocol.clone()),
                Cell::from(local),
                Cell::from(remote),
                Cell::from(c.state.clone()).style(Style::default().fg(state_color)),
                Cell::from(pid_str),
                Cell::from(c.process_name.clone()),
                Cell::from(service),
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
            Constraint::Min(22),
            Constraint::Min(22),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Min(16),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " All Connections ({}) {filter_info}",
                filtered.len()
            )),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    );

    f.render_stateful_widget(table, area, &mut app.connections_state);
}
