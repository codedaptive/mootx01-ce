//! How a composed recall's gather sets combine.

use serde::{Deserialize, Serialize};

/// How the gather sources' sets combine. Serialized as a camelCase string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GatherCombine {
    /// Every id any source returned, in source order, each once.
    Union,
    /// The ids every source returned, in the first source's order.
    Intersect,
    /// Each source after the first is scoped to the previous source's set (a
    /// search through `Filter::IdIn`; a chain walk keeps only the ids the set
    /// holds); the result is the last source's set.
    Feed,
}
