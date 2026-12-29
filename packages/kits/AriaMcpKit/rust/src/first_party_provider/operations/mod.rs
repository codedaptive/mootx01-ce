//! The provider's operations over the v2 services, one module per family.
//! Twin of the operation switch in Swift `FirstPartyProviderExecutor`.
//!
//! Every read runs under the no-grant tier, passed explicitly, so a live
//! unlock grant never widens a provider call (R-363). Exportable-only applies
//! when the caller asks for it with `filter: "exportable"` on search or
//! precise recall: the public decoders map that filter to the exportable
//! frame, as Swift's exportable-only context does.

mod ceilings;
mod core_memory;
mod decode;
mod diagnostics;
mod journal;
mod list_lenses;
mod mutation;
mod normalize_names;
mod recall;
mod run;

use ceilings::{CEILING, CORE_CEILING};
use decode::decode;

pub(super) use mutation::is_user_decision;
pub(super) use run::run;

#[cfg(test)]
mod core_memory_tests;
#[cfg(test)]
mod diagnostics_tests;
#[cfg(test)]
mod journal_tests;
#[cfg(test)]
mod list_lenses_tests;
#[cfg(test)]
mod mutation_tests;
#[cfg(test)]
mod normalize_names_tests;
#[cfg(test)]
mod recall_tests;
