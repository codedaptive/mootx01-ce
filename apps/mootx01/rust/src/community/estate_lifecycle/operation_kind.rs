//! `OperationKind`: whether the stored operation is migrating or cancelled.
//!
//! No test file of its own: a plain enum with no behaviour;
//! tests/integration/community_estate_lifecycle/cancel.rs covers how it is
//! written.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OperationKind {
    Migrating,
    Cancelled,
}
