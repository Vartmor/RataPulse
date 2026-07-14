use sysinfo::System;

use crate::app::{ProcKey, SortColumn, SortDirection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcStatus {
    Running,
    Sleeping,
    Idle,
    Zombie,
    Stopped,
    Other,
}

#[derive(Debug, Clone)]
pub struct ProcessRow {
    pub pid: u32,
    pub start_time: u64,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub command: String,
    pub user: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub status: ProcStatus,
}

impl ProcessRow {
    pub fn key(&self) -> ProcKey {
        ProcKey {
            pid: self.pid,
            start_time: self.start_time,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SystemSummary {
    pub cpu_percent: f32,
    pub mem_used_bytes: u64,
    pub mem_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub load_avg_1m: f64,
    pub uptime_secs: u64,
}

/// Owns the sysinfo handle so the rest of the app never touches it directly.
pub struct Sampler {
    system: System,
}

impl Sampler {
    /// Takes the first sample. CPU percentages are a delta between two samples,
    /// so they are only meaningful from the second `refresh` onwards.
    pub fn new() -> Self {
        todo!("Phase 2")
    }

    /// Refreshes only the fields the UI shows, to keep /proc reads cheap.
    pub fn refresh(&mut self) {
        todo!("Phase 2")
    }

    pub fn summary(&self) -> SystemSummary {
        todo!("Phase 2")
    }

    pub fn processes(&self) -> Vec<ProcessRow> {
        todo!("Phase 2")
    }
}

/// Case-insensitive match against name, command and PID.
pub fn filter(_rows: Vec<ProcessRow>, _needle: &str) -> Vec<ProcessRow> {
    todo!("Phase 3")
}

pub fn sort(_rows: &mut [ProcessRow], _column: SortColumn, _direction: SortDirection) {
    todo!("Phase 2")
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let minutes = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_by_unit() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(16 * 1024 * 1024 * 1024), "16.0 GB");
    }

    #[test]
    fn formats_uptime_by_magnitude() {
        assert_eq!(format_uptime(90), "1m");
        assert_eq!(format_uptime(3 * 3600 + 25 * 60), "3h 25m");
        assert_eq!(format_uptime(2 * 86_400 + 3600), "2d 1h");
    }
}
