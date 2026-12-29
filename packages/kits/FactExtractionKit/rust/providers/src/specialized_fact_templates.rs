//! Template selection shares the router's registry; canonical predicates remain stable.

mod authorized_predicates;
mod bind_exact_values;
mod bind_native_evidence;
mod bind_speaker_evidence;
mod check_evidence_scope;
#[cfg(test)]
mod check_predicate_evidence_scope;
mod check_scope_flags;
mod choices;
mod for_shape;
mod tiny_topic;
mod topic;
mod unsupported_language;
mod validate;
#[cfg(test)]
mod evidence_scope_regressions;

pub(crate) use authorized_predicates::authorized_predicates;
pub(crate) use bind_exact_values::bind_exact_values;
pub(crate) use bind_native_evidence::bind_native_evidence;
pub(crate) use check_evidence_scope::check_evidence_scope;
pub use for_shape::for_shape;
pub use tiny_topic::tiny_topic;
pub use topic::topic;
pub(crate) use unsupported_language::unsupported_language;
pub use validate::validate;
