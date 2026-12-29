// `RecipeIdentity`: what an activation adds to the extractor's spec in its
// recipe id.

use fact_extraction_kit::{FactQualificationPolicy, FactQualifier, FactShapeCapability};

/// What an activation adds to the extractor's spec in its recipe id. Every
/// field is `None` when absent, and the source writes it as `null`.
pub(crate) struct RecipeIdentity<'a> {
    pub execution: Option<String>,
    /// `None` for an extractor that is not shaped; a shaped extractor with no
    /// capabilities is `Some(vec![])`, a different recipe.
    pub capabilities: Option<Vec<FactShapeCapability>>,
    pub qualifier: Option<&'a dyn FactQualifier>,
    pub policy: Option<&'a FactQualificationPolicy>,
    pub language_hint: Option<&'a str>,
}
