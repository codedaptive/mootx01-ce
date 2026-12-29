use serde_json::Value;

/// The `moot_recall_composed` projection: one row per returned member body,
/// and the meta entry the surface places at `meta.composed`.
#[derive(Debug, Clone, PartialEq)]
pub struct V2ComposedRecallData {
    /// The rows, in unit order then member order.
    pub results: Vec<Value>,
    /// The per-stage counts, the requested signals whose column could not be
    /// read, and each unit's cut member.
    pub meta: Value,
}
