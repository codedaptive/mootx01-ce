//! `V2JsonImportRequest`: the `moot_json_import` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2JsonImportRequest {
    pub path: String,
    pub estate_id: Option<Uuid>,
    /// When true the MCP reply carries `id_map` in its structured data and a
    /// second text block holding `{"id_map":{"<record id>":"<drawer id>"}}`
    /// alongside the prose receipt; when false or omitted it carries neither
    /// Advertised in the catalog. The surface layer emits both.
    pub return_id_map: bool,
    pub topics: String,
}
