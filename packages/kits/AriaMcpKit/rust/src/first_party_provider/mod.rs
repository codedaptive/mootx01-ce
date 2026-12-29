//! The first-party provider: the fixed, independently versioned operation
//! contract a native manager calls on the authenticated lane.
//!
//! Twin of Swift `FirstPartyProviderCatalog`, `FirstPartyProviderAdmission`
//! and `FirstPartyProviderExecutor` (`Sources/AriaMCP`). Rust serves it only
//! through `Dispatcher::handle_authenticated` for the manager session (S-533);
//! the open lanes never list or dispatch it. The contract (28 operations, its
//! compatibility tuples and the per-tuple argument grammars) is
//! `docs/reference/FIRST_PARTY_PROVIDER_INTERFACE.md`.
//!
//! The catalog is separate from the selected public v2 catalog: public
//! selection may change with build capabilities, while this contract changes
//! only with its own version.

mod admission;
mod arguments_not_an_object;
mod call;
mod capabilities;
mod catalog;
mod compatibility;
mod contract_identity;
mod discovery;
mod executor;
mod operations;
mod provider_host;
mod refusal;
mod session;
mod sessions;
mod validation;

#[cfg(test)]
mod admission_tests;
#[cfg(test)]
mod annotation_vector_tests;
#[cfg(test)]
mod arguments_not_an_object_tests;
#[cfg(test)]
mod call_test_support;
#[cfg(test)]
mod call_tests;
#[cfg(test)]
mod capabilities_tests;
#[cfg(test)]
mod compatibility_tests;
#[cfg(test)]
mod contract_identity_tests;
#[cfg(test)]
mod discovery_tests;
#[cfg(test)]
mod executor_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod sessions_tests;

pub use capabilities::capabilities;
pub use catalog::{capability_digest, descriptors};
pub use compatibility::compatibility;
pub use contract_identity::{
    CONTRACT_VERSION, LEGACY_CAPABILITY_DIGEST, LEGACY_CONTRACT_VERSION, PREVIOUS_CAPABILITY_DIGEST,
    PREVIOUS_CONTRACT_VERSION, PRIOR_CAPABILITY_DIGEST, PRIOR_CONTRACT_VERSION, PROVIDER_NAME,
    SUPPORTED_ARIA_VERSION,
};
pub use discovery::discovery;
pub use validation::{admitted_contract_version, validate_arguments};

pub(crate) use admission::dispatch;
pub(crate) use catalog::{is_provider_tool, tool_list};
pub(crate) use provider_host::ProviderHost;
pub(crate) use sessions::Sessions;
