use std::time::Duration;

use crate::app::{SortColumn, SortDirection};

/// Compile-time defaults for now; a config file is out of scope for v1.
pub struct Config {
    pub refresh_interval: Duration,
    pub sort_column: SortColumn,
    pub sort_direction: SortDirection,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_interval: Duration::from_millis(750),
            sort_column: SortColumn::Cpu,
            sort_direction: SortDirection::Descending,
        }
    }
}

/// Below this the table is replaced by a "terminal too small" notice.
pub const MIN_WIDTH: u16 = 60;
pub const MIN_HEIGHT: u16 = 10;
