pub mod cleanup;
pub mod services;
pub mod network;

use crate::app::App;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame,
};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Content
            Constraint::Length(3), // Footer
        ])
        .split(f.area());

    draw_header(f, app, chunks[0]);
    
    match app.mode {
        crate::app::AppMode::Cleanup => cleanup::draw(f, app, chunks[1]),
        crate::app::AppMode::Services => services::draw(f, app, chunks[1]),
        crate::app::AppMode::Network => network::draw(f, app, chunks[1]),
    }
    
    draw_footer(f, app, chunks[2]);

    if app.show_help {
        draw_help_popup(f, app);
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let titles = vec!["[1] Cleanup", "[2] Services", "[3] Network"];
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title(format!(
            " RAZOR │ {} │ {} ",
            app.system_info.short_version_string(),
            if app.system_info.is_root() { "root: ✓" } else { "root: ✗" }
        )))
        .select(app.mode.tab_number() - 1)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
    
    f.render_widget(tabs, area);
}

fn draw_footer(f: &mut Frame, _app: &App, area: Rect) {
    let help_text = vec![
        Span::raw("j/k: navigate │ "),
        Span::raw("space: select │ "),
        Span::raw("enter: action │ "),
        Span::raw("?: help │ "),
        Span::raw("q: quit"),
    ];
    
    let footer = Paragraph::new(Line::from(help_text))
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Gray));
    
    f.render_widget(footer, area);
}

fn draw_help_popup(f: &mut Frame, _app: &App) {
    let area = centered_rect(60, 50, f.area());
    
    let help_text = vec![
        Line::from(vec![Span::styled("RAZOR HELP", Style::default().add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from("Navigation:"),
        Line::from("  j/k or ↑/↓  - Move up/down"),
        Line::from("  1/2/3       - Switch tabs"),
        Line::from("  Tab         - Next tab"),
        Line::from(""),
        Line::from("Actions:"),
        Line::from("  Space       - Select/toggle item"),
        Line::from("  Enter       - Execute action"),
        Line::from("  ?           - Toggle this help"),
        Line::from("  q/Esc       - Quit"),
        Line::from(""),
        Line::from("Cleanup Mode:"),
        Line::from("  Space       - Select files to delete"),
        Line::from("  Enter       - Delete selected"),
        Line::from(""),
        Line::from("Services Mode:"),
        Line::from("  Space/Enter - Enable/disable service"),
        Line::from(""),
        Line::from("Network Mode:"),
        Line::from("  Space/Enter - Block/allow connection"),
    ];
    
    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title(" Help "))
        .style(Style::default().bg(Color::Black).fg(Color::White));
    
    f.render_widget(help, area);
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
