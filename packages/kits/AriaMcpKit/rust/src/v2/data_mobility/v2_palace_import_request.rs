//! `V2PalaceImportRequest`: the `moot_palace_import` arguments.

use uuid::Uuid;

use super::V2ImportMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2PalaceImportRequest { pub palace_path: String, pub mode: Option<V2ImportMode>, pub estate_id: Option<Uuid>, pub topics: String }
