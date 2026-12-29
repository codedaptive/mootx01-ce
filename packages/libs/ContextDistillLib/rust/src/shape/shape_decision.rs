//! `ShapeDecision`: structural classification with auditable evidence.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Structural classification with auditable evidence.
///
/// Mirrors Python's `ShapeDecision` frozen dataclass from
/// `record_shape_classifier.py`. Fields serialise with the exact key names
/// the oracle produces so `serde_json::to_value` can be compared to the
/// oracle "shape" field directly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeDecision {
    /// Primary shape label.
    pub primary: String,

    /// All active shape labels, sorted by score descending then
    /// alphabetically ascending. Serialises as a JSON array.
    pub labels: Vec<String>,

    /// Raw scores for each of the five shape dimensions.
    pub scores: HashMap<String, i32>,

    /// Observable document topology features — integer counts and
    /// percentages — used to derive the scores.
    pub features: HashMap<String, i64>,

    /// Difference between the top-ranked score and the second-ranked
    /// score. Zero means two shape dimensions tied at the top.
    pub confidence_margin: i32,
}
