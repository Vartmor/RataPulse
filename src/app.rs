use std::time::Duration;

use crate::action::Action;
use crate::config::Config;
use crate::system::{ProcessRow, SystemSummary};

/// How many rows `PageUp`/`PageDown` move. Phase 2 will derive this from the
/// height of the table instead.
const PAGE: usize = 10;

/// Identity of a process across refreshes. PID alone is not enough: a PID can be
/// reused by a new process between two ticks, which would send a signal to the
/// wrong target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcKey {
    pub pid: u32,
    pub start_time: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Pid,
    Name,
    Cpu,
    Memory,
}

impl SortColumn {
    pub fn label(self) -> &'static str {
        match self {
            SortColumn::Pid => "PID",
            SortColumn::Name => "NAME",
            SortColumn::Cpu => "CPU",
            SortColumn::Memory => "MEM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    pub fn arrow(self) -> &'static str {
        match self {
            SortDirection::Ascending => "↑",
            SortDirection::Descending => "↓",
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    None,
    Details(ProcKey),
    Sort,
    Help,
    Confirm(ConfirmRequest),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmRequest {
    pub target: ProcKey,
    pub name: String,
    pub signal: crate::signal::Sig,
}

pub struct App {
    pub processes: Vec<ProcessRow>,
    pub selected: usize,
    pub summary: SystemSummary,
    pub filter: String,
    pub sort_column: SortColumn,
    pub sort_direction: SortDirection,
    pub input_mode: InputMode,
    pub dialog: Dialog,
    pub refresh_interval: Duration,
    pub paused: bool,
    pub status_message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(config: &Config) -> Self {
        Self {
            processes: Vec::new(),
            selected: 0,
            summary: SystemSummary::default(),
            filter: String::new(),
            sort_column: config.sort_column,
            sort_direction: config.sort_direction,
            input_mode: InputMode::Normal,
            dialog: Dialog::None,
            refresh_interval: config.refresh_interval,
            paused: false,
            status_message: None,
            should_quit: false,
        }
    }

    /// Single entry point for state changes; the UI layer never mutates state.
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::Tick | Action::Refresh => {} // Phase 2: sample the system.
            Action::TogglePause => self.paused = !self.paused,

            Action::SelectNext => self.select_by(1),
            Action::SelectPrev => self.select_by(-1),
            Action::PageDown => self.select_by(PAGE as isize),
            Action::PageUp => self.select_by(-(PAGE as isize)),
            Action::SelectFirst => self.selected = 0,
            Action::SelectLast => self.selected = self.processes.len().saturating_sub(1),

            Action::CloseDialog => {
                self.dialog = Dialog::None;
                self.input_mode = InputMode::Normal;
            }

            // Phase 3 and 4.
            _ => {}
        }
    }

    fn select_by(&mut self, delta: isize) {
        if self.processes.is_empty() {
            self.selected = 0;
            return;
        }
        let last = self.processes.len() - 1;
        let target = self.selected as isize + delta;
        self.selected = target.clamp(0, last as isize) as usize;
    }

    /// Re-applies filter + sort and keeps the selection anchored to the same
    /// process, falling back to the nearest row when it has exited.
    fn reconcile(&mut self) {
        todo!("Phase 2")
    }

    pub fn selected_process(&self) -> Option<&ProcessRow> {
        self.processes.get(self.selected)
    }
}
