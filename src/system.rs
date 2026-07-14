use std::collections::HashMap;

use nix::unistd::{Uid, User};
use sysinfo::{ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind};

use crate::app::{ProcKey, SortColumn, SortDirection};

/// Only what the table shows. `nothing()` still leaves `tasks` on — on Linux
/// sysinfo counts every thread as a process of its own, which both floods the
/// table (2400 rows instead of 490) and makes each tick walk /proc/<pid>/task.
fn process_refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing()
        .with_cpu()
        .with_memory()
        .with_cmd(UpdateKind::OnlyIfNotSet)
        .with_user(UpdateKind::OnlyIfNotSet)
        .without_tasks()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcStatus {
    Running,
    Sleeping,
    Idle,
    Zombie,
    Stopped,
    Other,
}

impl ProcStatus {
    pub fn label(self) -> &'static str {
        match self {
            ProcStatus::Running => "Running",
            ProcStatus::Sleeping => "Sleeping",
            ProcStatus::Idle => "Idle",
            ProcStatus::Zombie => "Zombie",
            ProcStatus::Stopped => "Stopped",
            ProcStatus::Other => "Other",
        }
    }
}

impl From<ProcessStatus> for ProcStatus {
    fn from(status: ProcessStatus) -> Self {
        match status {
            ProcessStatus::Run => ProcStatus::Running,
            ProcessStatus::Sleep => ProcStatus::Sleeping,
            ProcessStatus::Idle => ProcStatus::Idle,
            ProcessStatus::Zombie => ProcStatus::Zombie,
            ProcessStatus::Stop => ProcStatus::Stopped,
            _ => ProcStatus::Other,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessRow {
    pub pid: u32,
    pub start_time: u64,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub command: String,
    pub user: String,
    pub uid: Option<u32>,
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

    pub fn memory_percent(&self, total_bytes: u64) -> f32 {
        if total_bytes == 0 {
            return 0.0;
        }
        self.memory_bytes as f32 / total_bytes as f32 * 100.0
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
    /// CPU usage is a delta between two samples, so it means nothing until the
    /// second refresh has landed.
    pub cpu_ready: bool,
}

/// Owns the sysinfo handle so the rest of the app never touches it directly.
pub struct Sampler {
    system: System,
    /// uid -> name. `getpwuid_r` hits NSS, so the answer is cached; an account's
    /// name does not change while we are running.
    user_names: HashMap<u32, String>,
    samples: u32,
}

impl Sampler {
    /// Takes the first sample, so the first frame already has a process list.
    /// Its CPU numbers are still zero — see [`SystemSummary::cpu_ready`].
    pub fn new() -> Self {
        let mut sampler = Self {
            system: System::new(),
            user_names: HashMap::new(),
            samples: 0,
        };
        sampler.refresh();
        sampler
    }

    pub fn refresh(&mut self) {
        // The process refresh takes the global CPU snapshot itself and divides
        // each process' CPU time by that interval. Calling `refresh_cpu_usage()`
        // beforehand shortens the interval it sees and inflates every process'
        // CPU by several times over, so this must stay the only CPU refresh.
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true, // drop processes that have exited
            process_refresh_kind(),
        );
        self.system.refresh_memory();
        self.samples = self.samples.saturating_add(1);
    }

    pub fn summary(&self) -> SystemSummary {
        let load = System::load_average();
        SystemSummary {
            cpu_percent: self.system.global_cpu_usage(),
            mem_used_bytes: self.system.used_memory(),
            mem_total_bytes: self.system.total_memory(),
            swap_used_bytes: self.system.used_swap(),
            swap_total_bytes: self.system.total_swap(),
            load_avg_1m: load.one,
            uptime_secs: System::uptime(),
            cpu_ready: self.samples >= 2,
        }
    }

    pub fn processes(&mut self) -> Vec<ProcessRow> {
        let mut rows = Vec::with_capacity(self.system.processes().len());

        for p in self.system.processes().values() {
            let name = p.name().to_string_lossy().into_owned();

            // Kernel threads have an empty cmdline; fall back to the name so
            // the column is never blank.
            let command = if p.cmd().is_empty() {
                format!("[{name}]")
            } else {
                p.cmd()
                    .iter()
                    .map(|arg| arg.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(" ")
            };

            let uid = p.user_id().map(|uid| **uid);

            rows.push(ProcessRow {
                pid: p.pid().as_u32(),
                start_time: p.start_time(),
                parent_pid: p.parent().map(|pid| pid.as_u32()),
                name,
                command,
                user: String::new(), // resolved below, once the borrow ends
                cpu_percent: p.cpu_usage(),
                memory_bytes: p.memory(),
                status: p.status().into(),
                uid,
            });
        }

        for row in &mut rows {
            row.user = match row.uid {
                Some(uid) => self.user_name(uid),
                None => "-".to_string(),
            };
        }

        rows
    }

    /// sysinfo's own user list skips accounts whose shell is `/bin/false` — which
    /// is most daemons — so their processes would show no owner at all. Ask the
    /// system directly instead, and fall back to the raw uid.
    fn user_name(&mut self, uid: u32) -> String {
        if let Some(name) = self.user_names.get(&uid) {
            return name.clone();
        }
        let name = User::from_uid(Uid::from_raw(uid))
            .ok()
            .flatten()
            .map(|user| user.name)
            .unwrap_or_else(|| uid.to_string());
        self.user_names.insert(uid, name.clone());
        name
    }
}

/// Case-insensitive match against name, command and PID.
pub fn filter(rows: Vec<ProcessRow>, needle: &str) -> Vec<ProcessRow> {
    if needle.is_empty() {
        return rows;
    }
    let needle = needle.to_lowercase();
    rows.into_iter()
        .filter(|row| {
            row.name.to_lowercase().contains(&needle)
                || row.command.to_lowercase().contains(&needle)
                || row.pid.to_string().contains(&needle)
        })
        .collect()
}

pub fn sort(rows: &mut [ProcessRow], column: SortColumn, direction: SortDirection) {
    rows.sort_by(|a, b| {
        let ordering = match column {
            SortColumn::Pid => a.pid.cmp(&b.pid),
            SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortColumn::Cpu => a.cpu_percent.total_cmp(&b.cpu_percent),
            SortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
        };
        let ordering = match direction {
            SortDirection::Ascending => ordering,
            SortDirection::Descending => ordering.reverse(),
        };
        // PID as the tiebreaker keeps equal rows (very common: everything idle
        // at 0.0% CPU) from reshuffling on every refresh.
        ordering.then(a.pid.cmp(&b.pid))
    });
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

    fn row(pid: u32, name: &str, cpu: f32, mem: u64) -> ProcessRow {
        ProcessRow {
            pid,
            start_time: 1000,
            parent_pid: None,
            name: name.to_string(),
            command: format!("/usr/bin/{name} --flag"),
            user: "muhammed".to_string(),
            uid: Some(1000),
            cpu_percent: cpu,
            memory_bytes: mem,
            status: ProcStatus::Sleeping,
        }
    }

    fn pids(rows: &[ProcessRow]) -> Vec<u32> {
        rows.iter().map(|r| r.pid).collect()
    }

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

    #[test]
    fn sorts_by_cpu_descending() {
        let mut rows = vec![
            row(1, "a", 1.0, 100),
            row(2, "b", 30.0, 100),
            row(3, "c", 7.5, 100),
        ];
        sort(&mut rows, SortColumn::Cpu, SortDirection::Descending);
        assert_eq!(pids(&rows), [2, 3, 1]);
    }

    #[test]
    fn sorts_by_memory_ascending() {
        let mut rows = vec![
            row(1, "a", 0.0, 900),
            row(2, "b", 0.0, 100),
            row(3, "c", 0.0, 500),
        ];
        sort(&mut rows, SortColumn::Memory, SortDirection::Ascending);
        assert_eq!(pids(&rows), [2, 3, 1]);
    }

    #[test]
    fn sorts_by_name_case_insensitively() {
        let mut rows = vec![row(1, "Zsh", 0.0, 0), row(2, "bash", 0.0, 0)];
        sort(&mut rows, SortColumn::Name, SortDirection::Ascending);
        assert_eq!(pids(&rows), [2, 1]);
    }

    #[test]
    fn ties_break_on_pid_so_idle_rows_do_not_reshuffle() {
        let mut rows = vec![
            row(30, "a", 0.0, 0),
            row(10, "b", 0.0, 0),
            row(20, "c", 0.0, 0),
        ];
        sort(&mut rows, SortColumn::Cpu, SortDirection::Descending);
        assert_eq!(pids(&rows), [10, 20, 30]);
    }

    #[test]
    fn filters_on_name_command_and_pid() {
        let rows = vec![row(4212, "firefox", 0.0, 0), row(892, "sshd", 0.0, 0)];

        assert_eq!(pids(&filter(rows.clone(), "FIRE")), [4212]);
        assert_eq!(pids(&filter(rows.clone(), "/usr/bin/sshd")), [892]);
        assert_eq!(pids(&filter(rows.clone(), "892")), [892]);
        assert_eq!(pids(&filter(rows.clone(), "")), [4212, 892]);
        assert!(filter(rows, "nothing-matches").is_empty());
    }
}
