use crate::app::App;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .services_state
        .services
        .iter()
        .map(|service| {
            let status = if service.running { "●" } else { "○" };
            let status_color = if service.running { Color::Green } else { Color::Red };
            let lock = if service.sip_protected { " 🔒" } else { "" };
            let version_badge = if !service.min_version.is_empty() {
                format!(" [{}+]", service.min_version)
            } else {
                String::new()
            };
            
            let content = vec![
                Span::styled(status, Style::default().fg(status_color)),
                Span::raw(" "),
                Span::raw(&service.label),
                Span::styled(version_badge, Style::default().fg(Color::Cyan)),
                Span::styled(lock, Style::default().fg(Color::Yellow)),
            ];
            
            ListItem::new(Line::from(content))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" System Services ")
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(
        list,
        area,
        &mut ratatui::widgets::ListState::default().with_selected(Some(app.services_state.selected_index)),
    );
}
