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
        .network_state
        .connections
        .iter()
        .map(|conn| {
            let status = if conn.blocked { "✗" } else { "✓" };
            let status_color = if conn.blocked { Color::Red } else { Color::Green };
            
            let content = vec![
                Span::styled(status, Style::default().fg(status_color)),
                Span::raw(" "),
                Span::raw(format!("{:<20}", conn.process)),
                Span::raw(format!("{:<8}", conn.protocol)),
                Span::raw(format!("{:<25}", conn.local_addr)),
                Span::raw(" → "),
                Span::raw(&conn.remote_addr),
            ];
            
            ListItem::new(Line::from(content))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Network Connections ")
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
        &mut ratatui::widgets::ListState::default().with_selected(Some(app.network_state.selected_index)),
    );
}
