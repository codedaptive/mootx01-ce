// SessionId: the claim session a backend mints (QUEUEKIT_SPEC I-3).

use serde::{Deserialize, Serialize};

/// Session identifier minted by the backend at claim time (QUEUEKIT_SPEC I-3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub String);
