//! Canonical, build-independent capability digests for the ARIA v2 surface.
//!
//! This module deliberately accepts data-only operation definitions
//! (`CapabilityOperationDefinition`); `registry_capability_digest` builds them
//! from the registry's descriptors.  Keeping the digest core to those
//! definitions avoids making the digest depend on a build id or other runtime
//! state.

mod canonical_capability_bytes;
mod canonical_json_bytes;
mod capability_effect;
mod capability_effect_impl;
mod capability_operation_definition;
mod capability_operation_definition_from;
mod digest;
mod registry_capability_digest;
mod write_canonical_json;
mod write_json_string;

pub use canonical_capability_bytes::canonical_capability_bytes;
pub use canonical_json_bytes::canonical_json_bytes;
pub use capability_effect::CapabilityEffect;
pub use capability_operation_definition::CapabilityOperationDefinition;
pub use digest::capability_digest;
pub use registry_capability_digest::registry_capability_digest;
