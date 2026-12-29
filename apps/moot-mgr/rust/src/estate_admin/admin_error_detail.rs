// `AdminError::detail`: the human-readable line a verb result carries for an `AdminError`.

use super::AdminError;

impl AdminError {
    /// Human-readable detail for the verb result.
    pub fn detail(&self) -> String {
        match self {
            AdminError::InvalidRequest { detail } => format!("invalid request: {detail}"),
            AdminError::UnknownEstate { uuid } => format!("unknown estate '{uuid}'"),
            AdminError::EngineFailure { reason } => format!("estate operation failed: {reason}"),
            AdminError::EstateKeyUnavailable { reason } => {
                format!("estate key unavailable: {reason}; no estate was created")
            }
            AdminError::InsideInstallTree { refusal } => refusal.to_string(),
        }
    }
}
