use std::fmt;

pub type Result<T> = color_eyre::Result<T>;

/// Errors that are shown to the user in the status bar instead of aborting.
#[derive(Debug)]
pub enum AppError {
    /// EPERM: signalling a process owned by another user.
    PermissionDenied { pid: u32 },
    /// ESRCH, or the start time no longer matches (PID reuse).
    ProcessGone { pid: u32 },
    /// Terminal too small to draw the table.
    TerminalTooSmall { width: u16, height: u16 },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::PermissionDenied { pid } => {
                write!(f, "PID {pid}: yetki yok (root gerekebilir)")
            }
            AppError::ProcessGone { pid } => write!(f, "PID {pid}: süreç artık yok"),
            AppError::TerminalTooSmall { width, height } => {
                write!(
                    f,
                    "Terminal çok küçük: {width}x{height}, en az 60x10 gerekli"
                )
            }
        }
    }
}

impl std::error::Error for AppError {}
