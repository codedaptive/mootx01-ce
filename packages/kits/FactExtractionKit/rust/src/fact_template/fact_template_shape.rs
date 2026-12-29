use serde::{Deserialize, Serialize};

/// A template's output shape (contract 2.0.0 C1b): the slots its extractor
/// fills. A template's fields are its shape's slots, in order, then its
/// `extras`. Swift: `FactTemplateShape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FactTemplateShape {
    /// A property of a subject: `subject`, `value` (both required), `qualifier`.
    Factoid,
    /// Something done: `actor`, `action` (required), `object`, `when`, `where`, `outcome`.
    Fact,
}
impl FactTemplateShape {
    /// The shape's slots in order: the first fields of every template of this shape.
    pub fn slots(&self) -> &'static [&'static str] {
        match self {
            Self::Factoid => &["subject", "value", "qualifier"],
            Self::Fact => &["actor", "action", "object", "when", "where", "outcome"],
        }
    }
    /// The fields a template of this shape requires: exactly these.
    pub fn required_fields(&self) -> &'static [&'static str] {
        match self {
            Self::Factoid => &["subject", "value"],
            Self::Fact => &["action"],
        }
    }
}
