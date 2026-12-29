// `EstateAdminResult::of`: a result with no estate identity.

use super::EstateAdminResult;

impl EstateAdminResult {
    /// A success/failure result with no estate identity (the common refusal shape).
    pub fn of(ok: bool, detail: impl Into<String>) -> Self {
        EstateAdminResult {
            ok,
            detail: detail.into(),
            estate_uuid: None,
            mount_state: None,
        }
    }
}
