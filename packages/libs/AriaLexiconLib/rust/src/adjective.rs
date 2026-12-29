use serde::{Deserialize, Serialize};

/// One of the four cross-noun adjective categories. This crate names the
/// categories and the trust category's values (`TrustValue`); the other
/// categories' values are bitmap layout (spec section 5.5) and live in
/// LocusKit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Adjective {
    State,
    Trust,
    Sensitivity,
    Exportability,
}

#[cfg(test)]
#[path = "adjective_tests.rs"]
mod tests;
