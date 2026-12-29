use serde::{Deserialize, Serialize};

/// A storage shape's relationship to the drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NounRole {
    /// The drawer itself, the noun of the language.
    Primary,
    /// A representation of the drawer's content (a rung).
    Rung,
    /// An edge or event about drawers.
    Structure,
    /// What a verb leaves behind.
    Product,
}

#[cfg(test)]
#[path = "noun_role_tests.rs"]
mod tests;
