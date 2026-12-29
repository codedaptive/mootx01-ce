//! Wing-lexicon query expansion: the expander and the expanded query it returns.

mod wing_expanded_query;
#[allow(clippy::module_inception)]
mod wing_lexicon_expansion;

pub use wing_expanded_query::WingExpandedQuery;
pub use wing_lexicon_expansion::WingLexiconExpansion;
