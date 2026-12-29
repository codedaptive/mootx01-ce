use serde::{Deserialize, Serialize};

use super::FactTemplateProjectionCondition;

/// One predicate/object alternative; `when` absent means unconditional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactTemplateProjectionAlternative {
    /// A `FactShapeCatalog` predicate.
    pub predicate: String,
    /// The field whose value is the object.
    pub object: String,
    /// The condition this alternative needs; `None` is unconditional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<FactTemplateProjectionCondition>,
}
