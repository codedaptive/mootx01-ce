use serde::{Deserialize, Serialize};

/// The externally visible effect of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum V2OperationEffect {
    Read,
    Write,
}
