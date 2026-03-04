use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};

use crate::app::App;

pub mod footer;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let [content_area, footer_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).areas(area);

    frame.render_widget("hello world", content_area);

    footer::render(frame, footer_area);
}
