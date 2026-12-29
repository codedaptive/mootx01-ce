//! `ControlResult::new`.

use super::control_result::ControlResult;

impl ControlResult {
    pub fn new(ok: bool, detail: impl Into<String>) -> Self {
        ControlResult {
            ok,
            detail: detail.into(),
        }
    }
}
