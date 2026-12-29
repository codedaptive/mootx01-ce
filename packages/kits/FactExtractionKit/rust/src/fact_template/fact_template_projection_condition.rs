use serde::{Deserialize, Serialize};

/// A condition on one field: it holds when the field's value, lower-cased with
/// whitespace runs collapsed (`template_normalized`), is one of `values`. An
/// absent field normalises to "".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactTemplateProjectionCondition {
    /// The field whose normalised value is tested.
    pub field: String,
    /// The accepted normalised values (wire key `in`).
    #[serde(rename = "in")]
    pub values: Vec<String>,
}
