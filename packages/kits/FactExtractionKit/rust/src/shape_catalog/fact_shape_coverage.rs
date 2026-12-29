use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::FactSourceSpan;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactShapeCoverage {
    pub requested_shape_ids: Vec<String>,
    pub covered_spans_by_shape: BTreeMap<String, Vec<FactSourceSpan>>,
    pub unsupported_shape_ids: Vec<String>,
    pub unattempted_shape_ids: Vec<String>,
    pub complete: bool,
}
