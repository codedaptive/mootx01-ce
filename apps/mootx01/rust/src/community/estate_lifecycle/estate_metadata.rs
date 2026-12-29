//! `EstateMetadata`: the `estate-metadata.json` sidecar.
//!
//! No test file of its own: a plain record with no behaviour;
//! `tests/integration/community_estate_lifecycle/open.rs` reads one written
//! with Swift's keys.

use serde::{Deserialize, Serialize};

/// `estate-metadata.json`: the user-visible name, schema label and receipt id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateMetadata {
    pub name: String,
    #[serde(rename = "schemaVersion")]
    pub schema_version: String,
    #[serde(rename = "receiptID")]
    pub receipt_id: String,
}
