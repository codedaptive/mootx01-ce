//! `MemoryListPage`: one page of a memory listing.

use serde::Serialize;

use super::MemoryListProjection;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemoryListPage {
    pub memories: Vec<MemoryListProjection>,
    pub has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub revision: String,
}
