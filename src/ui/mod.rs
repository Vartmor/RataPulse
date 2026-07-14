//! Drawing only. Nothing in here mutates `App`.

mod confirm_dialog;
mod header;
mod help;
mod process_details;
mod process_table;
mod sort_dialog;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use crate::app::{App, Dialog};
use crate::config::{MIN_HEIGHT, MIN_WIDTH};

const KEYS: &[(&str, &str)] = &[
    ("↑↓", "Move"),
    ("/", "Search"),
    ("s", "Sort"),
    ("Enter", "Details"),
    ("t", "Term"),
    ("?", "Help"),
    ("q", "Quit"),
];

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        return;
    }

    let [header_area, table_area, footer_area] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(area);

    header::draw(frame, header_area, app);
    process_table::draw(frame, table_area, app);
    draw_footer(frame, footer_area, app);

    match &app.dialog {
        Dialog::None => {}
        Dialog::Sort => sort_dialog::draw(frame, area, app),
        // Phase 3 and 4.
        Dialog::Details(_) | Dialog::Help | Dialog::Confirm(_) => {}
    }
}

/// A box of the given size, centred over `area` and cleared of whatever was
/// drawn underneath it.
fn popup(frame: &mut Frame, area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    let rect = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, rect);
    rect
}

fn draw_too_small(frame: &mut Frame, area: Rect) {
    let text = vec![
        Line::from("RataPulse"),
        Line::from(format!("{}x{} too small", area.width, area.height)),
        Line::from(format!("need {MIN_WIDTH}x{MIN_HEIGHT}")),
    ];
    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::Yellow))
        .centered();
    frame.render_widget(paragraph, area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    // A status message (an error, usually) takes over the whole footer.
    if let Some(message) = &app.status_message {
        let paragraph = Paragraph::new(message.as_str())
            .style(Style::default().fg(Color::Black).bg(Color::Red))
            .block(Block::new());
        frame.render_widget(paragraph, area);
        return;
    }

    let mut spans = Vec::new();
    if app.paused {
        spans.push(Span::styled(
            " PAUSED ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(" "));
    }
    for (key, label) in KEYS {
        spans.push(Span::styled(
            *key,
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(format!(" {label}  ")));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}
