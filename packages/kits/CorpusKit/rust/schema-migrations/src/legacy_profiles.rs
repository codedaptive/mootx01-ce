// legacy_profiles.rs: the module index of the pinned table-carrying profile declarations.
//! The operating profiles as one declaration each, holding the union of the component tables
//! under the profile's own kit ID, with the ladder that brings an older profile row to that
//! layout. Only the upgrade runs them, before it gives each component its own ledger row.
//!
//! The versions are literals: a component that moves to a new version takes that hop on its own
//! ladder, and must not lengthen these.

mod legacy_attached_profile;
mod legacy_standalone_profile;

pub use legacy_attached_profile::legacy_attached_profile;
pub use legacy_standalone_profile::legacy_standalone_profile;
