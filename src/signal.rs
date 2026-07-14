use crate::app::ProcKey;
use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sig {
    Term,
    Kill,
}

impl Sig {
    pub fn label(self) -> &'static str {
        match self {
            Sig::Term => "SIGTERM",
            Sig::Kill => "SIGKILL",
        }
    }
}

/// Sends `sig` to `key.pid`, but only after re-reading the process and checking
/// that its start time still matches — otherwise the PID has been recycled and
/// the signal would hit an unrelated process.
///
/// The PID is always positive, so this can never signal a whole process group.
pub fn send(_key: ProcKey, _sig: Sig) -> Result<()> {
    todo!("Phase 4")
}
