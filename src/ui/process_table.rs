use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, TableState};
use unicode_width::UnicodeWidthStr;

use crate::app::App;
use crate::system::{ProcStatus, ProcessRow};

const HEADERS: [&str; 6] = ["PID", "USER", "CPU %", "MEM %", "STATUS", "COMMAND"];

const PID_W: u16 = 7;
const USER_W: u16 = 12;
const CPU_W: u16 = 7;
const MEM_W: u16 = 7;
const STATUS_W: u16 = 9;
const SPACING: u16 = 1;

const WIDTHS: [Constraint; 6] = [
    Constraint::Length(PID_W),
    Constraint::Length(USER_W),
    Constraint::Length(CPU_W),
    Constraint::Length(MEM_W),
    Constraint::Length(STATUS_W),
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

    let command_width = command_width(area);
    let total_memory = app.summary.mem_total_bytes;
    let cpu_ready = app.summary.cpu_ready;

    let rows: Vec<Row> = app
        .processes
        .iter()
        .map(|p| row(p, total_memory, cpu_ready, command_width))
        .collect();

    let table = Table::new(rows, WIDTHS)
        .header(header)
        .block(block)
        .column_spacing(SPACING)
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    // Local state: selection is owned by `App`, the widget just reads it. The
    // widget's own offset is what scrolls the list to keep it visible.
    let mut state = TableState::new().with_selected(Some(app.selected));
    frame.render_stateful_widget(table, area, &mut state);
}

fn row(p: &ProcessRow, total_memory: u64, cpu_ready: bool, command_width: usize) -> Row<'static> {
    let cpu = if cpu_ready {
        format!("{:>5.1}", p.cpu_percent)
    } else {
        "    -".to_string()
    };

    Row::new(vec![
        Cell::from(p.pid.to_string()),
        Cell::from(truncate(&p.user, USER_W as usize)),
        Cell::from(cpu),
        Cell::from(format!("{:>5.1}", p.memory_percent(total_memory))),
        Cell::from(Span::styled(p.status.label(), status_style(p.status))),
        Cell::from(truncate(&p.command, command_width)),
    ])
}

fn status_style(status: ProcStatus) -> Style {
    match status {
        ProcStatus::Running => Style::default().fg(Color::Green),
        ProcStatus::Zombie => Style::default().fg(Color::Red),
        ProcStatus::Stopped => Style::default().fg(Color::Yellow),
        _ => Style::default().fg(Color::Gray),
    }
}

/// Whatever the fixed columns, the borders and the spacing leave over.
fn command_width(area: Rect) -> usize {
    let fixed = PID_W + USER_W + CPU_W + MEM_W + STATUS_W + SPACING * 5;
    let borders = 2;
    area.width.saturating_sub(fixed + borders).max(10) as usize
}

/// Truncates on display width, not on `char` count: a CJK glyph is two columns
/// wide and would otherwise push the table out of alignment.
fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    if width <= 1 {
        return "…".to_string();
    }

    let mut out = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let w = UnicodeWidthStr::width(ch.to_string().as_str());
        if used + w > width - 1 {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_short_text_alone() {
        assert_eq!(truncate("firefox", 10), "firefox");
    }

    #[test]
    fn truncates_on_display_width() {
        assert_eq!(truncate("/usr/lib/firefox/firefox", 10), "/usr/lib/…");
    }

    #[test]
    fn counts_wide_glyphs_as_two_columns() {
        // Four columns of glyphs plus the ellipsis fits in six.
        assert_eq!(truncate("日本語テキスト", 6), "日本…");
    }
}
