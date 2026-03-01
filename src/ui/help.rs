use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect) {
    let popup = centered_rect(60, 60, area);
    f.render_widget(Clear, popup);

    let help_text = vec![
        Line::from(vec![
            Span::styled("Tab / Shift+Tab", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("  Switch tabs"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("j / ↓", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("           Move down"),
        ]),
        Line::from(vec![
            Span::styled("k / ↑", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("           Move up"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("/", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("               Start filter"),
        ]),
        Line::from(vec![
            Span::styled("Esc", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("             Clear filter / close help"),
        ]),
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("           Apply filter"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("s", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("               Scan common ports (Scanner tab)"),
        ]),
        Line::from(vec![
            Span::styled("r", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("               Refresh connections"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("?", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("               Toggle help"),
        ]),
        Line::from(vec![
            Span::styled("q", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("               Quit"),
        ]),
    ];

    let paragraph = Paragraph::new(help_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Help ")
            .style(Style::default().fg(Color::White).bg(Color::Black)),
    );

    f.render_widget(paragraph, popup);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
