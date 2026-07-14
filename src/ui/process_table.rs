use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, TableState};

use crate::app::App;

const HEADERS: [&str; 6] = ["PID", "USER", "CPU %", "MEM %", "STATUS", "COMMAND"];

const WIDTHS: [Constraint; 6] = [
    Constraint::Length(7),
    Constraint::Length(12),
    Constraint::Length(7),
    Constraint::Length(7),
    Constraint::Length(9),
    Constraint::Min(10),
];

/// PID / USER / CPU% / MEM% / STATUS / COMMAND. Long commands are truncated
/// with unicode-width so CJK and emoji do not break the column alignment.
pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered();

    if app.processes.is_empty() {
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let text = if app.filter.is_empty() {
            "no processes yet"
        } else {
            "no process matches the search"
        };
        frame.render_widget(
            Paragraph::new(Span::styled(text, Style::default().fg(Color::DarkGray))).centered(),
            inner,
        );
        return;
    }

    let header = Row::new(HEADERS.map(Cell::from))
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    // Phase 2 fills these in; the shape is already the one the app will use.
    let rows: Vec<Row> = Vec::new();

    let table = Table::new(rows, WIDTHS)
        .header(header)
        .block(block)
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    // Local state: selection is owned by `App`, the widget just reads it.
    let mut state = TableState::new().with_selected(Some(app.selected));
    frame.render_stateful_widget(table, area, &mut state);
}
