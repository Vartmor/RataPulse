use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, InputMode};
use crate::system::{format_bytes, format_uptime};

/// Title bar: CPU / RAM / swap / load / uptime, plus the search and sort line.
pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().title(Span::styled(
        " RataPulse ",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(vec![stats_line(app), search_line(app)]),
        inner,
    );
}

fn stats_line(app: &App) -> Line<'static> {
    let s = &app.summary;

    // Before the second sample lands there is nothing meaningful to show.
    if s.mem_total_bytes == 0 {
        return Line::from(Span::styled(
            "sampling...",
            Style::default().fg(Color::DarkGray),
        ));
    }

    let mem = format!(
        "{} / {}",
        format_bytes(s.mem_used_bytes),
        format_bytes(s.mem_total_bytes)
    );
    let swap = if s.swap_total_bytes == 0 {
        "off".to_string()
    } else {
        format!(
            "{} / {}",
            format_bytes(s.swap_used_bytes),
            format_bytes(s.swap_total_bytes)
        )
    };

    Line::from(vec![
        field("CPU", format!("{:.1}%", s.cpu_percent)),
        field("RAM", mem),
        field("SWAP", swap),
        field("LOAD", format!("{:.2}", s.load_avg_1m)),
        field("UP", format_uptime(s.uptime_secs)),
    ])
}

fn field(label: &str, value: String) -> Span<'static> {
    Span::raw(format!("{label} {value}   "))
}

fn search_line(app: &App) -> Line<'static> {
    let searching = app.input_mode == InputMode::Search;
    let label_color = if searching {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    Line::from(vec![
        Span::styled("Search: ", Style::default().fg(label_color)),
        Span::raw(format!(
            "{}{}",
            app.filter,
            if searching { "_" } else { "" }
        )),
        Span::raw("   "),
        Span::styled("Sort: ", Style::default().fg(Color::DarkGray)),
        Span::raw(format!(
            "{} {}",
            app.sort_column.label(),
            app.sort_direction.arrow()
        )),
    ])
}
