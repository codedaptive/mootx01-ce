//! `ControlResult`: the result of a gated control verb. Its constructor is in `control_result_new.rs`.

use serde::{Deserialize, Serialize};

/// Result of a gated control verb (POST /api/control/* and UDS responses).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlResult {
    pub ok: bool,
    pub detail: String,
}
