// PickMode: what pick returns from units arriving newest first.

use serde::{Deserialize, Serialize};

/// What `pick` returns from units arriving newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PickMode {
    /// The first units no other unit revises.
    Latest,
    /// Every unit, oldest first.
    Trace,
    /// The latest unit and the unit it replaced.
    Change,
}
