//! The result of a wing-lexicon query expansion.

#[derive(Debug, Clone, PartialEq)]
pub struct WingExpandedQuery {
    pub text: String,
    pub added_terms: Vec<String>,
    pub generation: Option<String>,
}
