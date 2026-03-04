use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, footer_area: Rect) {
    let help_commands = Paragraph::new(Line::from(vec![
        Span::styled(" h ", Style::new().fg(Color::LightMagenta).bold()),
        Span::raw("Health"),
        Span::styled(" q ", Style::new().fg(Color::LightMagenta).bold()),
        Span::raw("Quit"),
    ]))
    .block(Block::new().borders(Borders::TOP));
    frame.render_widget(help_commands, footer_area);
}
