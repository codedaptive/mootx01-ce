// JobId: a job's identifier (QUEUEKIT_INTERFACE § 2).

use serde::{Deserialize, Serialize};

/// Job identifier. Generated ids are 32 lowercase hex chars without hyphens;
/// caller-supplied ids may contain '-' (QUEUEKIT_INTERFACE § 2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobId(pub String);
