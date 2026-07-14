use std::time::Duration;

use crossterm::event::{self, Event as TermEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::action::Action;
use crate::app::{App, Dialog, InputMode, SortColumn};
use crate::error::Result;

#[derive(Debug, Clone)]
pub enum Event {
    Key(KeyEvent),
    Resize(u16, u16),
}

/// Waits at most `timeout` so the caller can tick on its own schedule.
/// Returns `None` when the timeout expires or the event is not one we act on.
pub fn next(timeout: Duration) -> Result<Option<Event>> {
    if !event::poll(timeout)? {
        return Ok(None);
    }
    let ev = match event::read()? {
        // Windows sends both Press and Release; only Press should act.
        TermEvent::Key(key) if key.kind == KeyEventKind::Press => Event::Key(key),
        TermEvent::Resize(w, h) => Event::Resize(w, h),
        _ => return Ok(None),
    };
    Ok(Some(ev))
}

/// Keybindings live here and nowhere else. What a key does depends on the open
/// dialog and the input mode, so the whole app is passed in — read-only.
pub fn to_action(event: Event, app: &App) -> Option<Action> {
    let Event::Key(key) = event else {
        // Resize needs no state change; the next draw picks up the new size.
        return None;
    };

    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }

    if app.input_mode == InputMode::Search {
        return search_mode(key);
    }

    match app.dialog {
        Dialog::Sort => sort_dialog(key),
        _ => normal_mode(key),
    }
}

fn normal_mode(key: KeyEvent) -> Option<Action> {
    let action = match key.code {
        KeyCode::Char('q') => Action::Quit,
        KeyCode::Char('r') => Action::Refresh,
        KeyCode::Char(' ') => Action::TogglePause,
        KeyCode::Char('s') => Action::OpenSort,

        KeyCode::Down | KeyCode::Char('j') => Action::SelectNext,
        KeyCode::Up | KeyCode::Char('k') => Action::SelectPrev,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::Home | KeyCode::Char('g') => Action::SelectFirst,
        KeyCode::End | KeyCode::Char('G') => Action::SelectLast,

        KeyCode::Esc => Action::CloseDialog,

        _ => return None,
    };
    Some(action)
}

fn sort_dialog(key: KeyEvent) -> Option<Action> {
    let action = match key.code {
        KeyCode::Esc | KeyCode::Char('s') | KeyCode::Char('q') => Action::CloseDialog,
        KeyCode::Char('d') | KeyCode::Enter => Action::ToggleSortDirection,
        KeyCode::Char(c) => {
            let column = SortColumn::ALL.iter().find(|col| col.hotkey() == c)?;
            Action::SetSort(*column)
        }
        _ => return None,
    };
    Some(action)
}

fn search_mode(key: KeyEvent) -> Option<Action> {
    // Phase 3 wires `/` up; until then nothing puts the app in this mode.
    let action = match key.code {
        KeyCode::Esc => Action::ClearSearch,
        KeyCode::Enter => Action::CloseDialog,
        KeyCode::Backspace => Action::SearchBackspace,
        KeyCode::Char(c) => Action::SearchInput(c),
        _ => return None,
    };
    Some(action)
}
