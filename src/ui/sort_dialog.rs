use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, SortColumn};

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let rect = super::popup(frame, area, 34, SortColumn::ALL.len() as u16 + 4);

    let block = Block::bordered()
        .title(Span::styled(
            " Sort ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Cyan));

    let mut lines: Vec<Line> = SortColumn::ALL
        .iter()
        .map(|&column| {
            let current = column == app.sort_column;
            let marker = if current { "›" } else { " " };
            let arrow = if current {
                app.sort_direction.arrow()
            } else {
                " "
            };
            Line::from(vec![
                Span::raw(format!("{marker} ")),
                Span::styled(
                    format!("{}", column.hotkey()),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!("  {:<6} {arrow}", column.label())),
            ])
            .style(if current {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            })
        })
        .collect();

    lines.push(Line::from(Span::styled(
        "  d/Enter flip   Esc close",
        Style::default().fg(Color::DarkGray),
    )));

    frame.render_widget(Paragraph::new(lines).block(block), rect);
}
