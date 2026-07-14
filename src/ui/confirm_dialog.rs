use ratatui::{Frame, layout::Rect};

use crate::app::ConfirmRequest;

/// SIGKILL is styled more loudly than SIGTERM; the default answer is always no.
pub fn draw(_frame: &mut Frame, _area: Rect, _request: &ConfirmRequest) {
    todo!("Phase 4")
}
