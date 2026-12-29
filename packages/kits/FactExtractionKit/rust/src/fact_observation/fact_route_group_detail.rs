use std::collections::BTreeMap;

use crate::FactRouterOutput;

/// One finder group's routing of a record, as the router decided it
/// (`route_record`): the per-variant probabilities it read and the output it
/// produced. Swift: `FactRouteGroupDetail`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactRouteGroupDetail {
    /// The finder's name (`fact`, `factoid`).
    pub finder: String,
    /// Variant id → per span (record order) → template → the variant's
    /// probability (the mean of its seed members', summed in seed order).
    pub variant_probabilities: BTreeMap<String, Vec<BTreeMap<String, f64>>>,
    /// The router's bins, send list and bitmaps for the record.
    pub output: FactRouterOutput,
}
