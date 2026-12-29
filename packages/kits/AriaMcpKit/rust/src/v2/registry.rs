//! Effective v2 registry construction: filters a catalog input by availability
//! and rejects duplicate identities, public names and directory records.

mod v2_capability_digest_input;
mod v2_capability_digest_input_impl;
mod v2_catalog_input;
mod v2_effective_registry;
mod v2_effective_registry_impl;
mod v2_registry_error;
mod v2_registry_error_display;
mod v2_registry_error_error;

pub use v2_capability_digest_input::V2CapabilityDigestInput;
pub use v2_catalog_input::V2CatalogInput;
pub use v2_effective_registry::V2EffectiveRegistry;
pub use v2_registry_error::V2RegistryError;
