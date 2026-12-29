// AriaLexiconLib: the ARIA grammar as data.
//
// One noun, nine verbs, four adjective categories (with the trust
// category's seven values named), and the verb-noun acceptance matrix.
// Pure lookups only: no behavior of its own, no
// state, no I/O, no error type. The canonical statement of the grammar is docs/concepts/ARIA_LEXICON.md.
//
// The verb count (nine) and the adjective category count (four) are
// fixed by architecture spec invariants I-7 and I-8.

mod grammar;
mod noun_role;
mod noun;
mod noun_impl;
mod flow;
mod verb;
mod verb_impl;
mod adjective;
mod adjective_impl;
mod trust_value;
mod trust_value_impl;
mod accepted_verbs;
mod accepts;

pub use grammar::GRAMMAR;
pub use noun_role::NounRole;
pub use noun::Noun;
pub use flow::Flow;
pub use verb::Verb;
pub use adjective::Adjective;
pub use trust_value::TrustValue;
pub use accepted_verbs::accepted_verbs;
pub use accepts::accepts;
