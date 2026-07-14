// Scaffold: modules are filled in over Phase 2-4, see PLAN.md.
#![allow(dead_code)]

mod action;
mod app;
mod config;
mod error;
mod event;
mod signal;
mod system;
mod ui;

use std::time::Instant;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::action::Action;
use crate::app::App;
use crate::config::Config;

fn main() -> Result<()> {
    // color-eyre first: `ratatui::init` chains its terminal-restoring hook on
    // top of whatever hook is installed, so a panic still leaves a sane shell.
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal, Config::default());
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, config: Config) -> Result<()> {
    let mut app = App::new(&config);
    let mut last_tick = Instant::now();

    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &app))?;

        let timeout = app.refresh_interval.saturating_sub(last_tick.elapsed());
        if let Some(ev) = event::next(timeout)?
            && let Some(action) = event::to_action(ev, app.input_mode)
        {
            app.update(action);
        }

        if last_tick.elapsed() >= app.refresh_interval {
            if !app.paused {
                app.update(Action::Tick);
            }
            last_tick = Instant::now();
        }
    }

    Ok(())
}
