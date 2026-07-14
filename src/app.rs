use std::time::Duration;

use crate::action::Action;
use crate::config::Config;
use crate::system::{self, ProcessRow, Sampler, SystemSummary};

/// How many rows `PageUp`/`PageDown` move.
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
    pub const ALL: [SortColumn; 4] = [
        SortColumn::Cpu,
        SortColumn::Memory,
        SortColumn::Pid,
        SortColumn::Name,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SortColumn::Pid => "PID",
            SortColumn::Name => "NAME",
            SortColumn::Cpu => "CPU",
            SortColumn::Memory => "MEM",
        }
    }

    /// Key that picks this column inside the sort dialog.
    pub fn hotkey(self) -> char {
        match self {
            SortColumn::Pid => 'p',
            SortColumn::Name => 'n',
            SortColumn::Cpu => 'c',
            SortColumn::Memory => 'm',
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
    sampler: Sampler,
    /// Rows as shown: filtered, then sorted.
    pub processes: Vec<ProcessRow>,
    pub selected: usize,
    /// Whether the cursor follows its process across refreshes. Until the user
    /// moves it, the cursor sits on the top row and stays there while the list
    /// churns underneath — following whatever happened to be first on the very
    /// first sample (when every CPU reading is still zero) would drag the view
    /// into the middle of the list.
    anchored: bool,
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
        let mut app = Self {
            sampler: Sampler::new(),
            processes: Vec::new(),
            selected: 0,
            anchored: false,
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
        };
        app.summary = app.sampler.summary();
        app.reload();
        app
    }

    /// Single entry point for state changes; the UI layer never mutates state.
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::Tick | Action::Refresh => self.sample(),
            Action::TogglePause => self.paused = !self.paused,

            Action::SelectNext => self.select_by(1),
            Action::SelectPrev => self.select_by(-1),
            Action::PageDown => self.select_by(PAGE as isize),
            Action::PageUp => self.select_by(-(PAGE as isize)),
            Action::SelectLast => {
                self.selected = self.processes.len().saturating_sub(1);
                self.anchored = true;
            }
            // Going back to the top also goes back to following the top row.
            Action::SelectFirst => {
                self.selected = 0;
                self.anchored = false;
            }

            Action::OpenSort => self.dialog = Dialog::Sort,
            Action::SetSort(column) => {
                // Picking the column you are already on flips the direction,
                // like clicking a table header twice.
                if self.sort_column == column {
                    self.sort_direction = self.sort_direction.flipped();
                } else {
                    self.sort_column = column;
                }
                self.dialog = Dialog::None;
                self.resort();
            }
            Action::ToggleSortDirection => {
                self.sort_direction = self.sort_direction.flipped();
                self.resort();
            }

            Action::CloseDialog => {
                self.dialog = Dialog::None;
                self.input_mode = InputMode::Normal;
            }

            // Phase 3 and 4.
            _ => {}
        }
    }

    /// Reads the system again, then rebuilds the visible rows.
    fn sample(&mut self) {
        self.sampler.refresh();
        self.summary = self.sampler.summary();
        self.reload();
    }

    /// Re-orders the list and puts the cursor back on top: after asking for
    /// "sort by memory" what you want to look at is the new first row, not the
    /// row you happened to be standing on before.
    fn resort(&mut self) {
        self.selected = 0;
        self.anchored = false;
        self.reload();
    }

    /// Re-applies filter + sort and keeps the selection anchored to the same
    /// process, falling back to the nearest row when it has exited.
    fn reload(&mut self) {
        let anchor = if self.anchored {
            self.selected_process().map(ProcessRow::key)
        } else {
            None
        };

        let mut rows = system::filter(self.sampler.processes(), &self.filter);
        system::sort(&mut rows, self.sort_column, self.sort_direction);
        self.processes = rows;

        if !self.anchored {
            self.selected = 0;
            return;
        }

        self.selected = match anchor.and_then(|key| self.index_of(key)) {
            Some(index) => index,
            // The anchor is gone (exited, or filtered out): stay where we are in
            // the list rather than jumping back to the top.
            None => self.selected.min(self.processes.len().saturating_sub(1)),
        };
    }

    fn index_of(&self, key: ProcKey) -> Option<usize> {
        self.processes.iter().position(|row| row.key() == key)
    }

    fn select_by(&mut self, delta: isize) {
        if self.processes.is_empty() {
            self.selected = 0;
            return;
        }
        let last = self.processes.len() - 1;
        let target = self.selected as isize + delta;
        self.selected = target.clamp(0, last as isize) as usize;
        self.anchored = self.selected != 0;
    }

    pub fn selected_process(&self) -> Option<&ProcessRow> {
        self.processes.get(self.selected)
    }
}
