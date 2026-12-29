//! LocusKit manifest.
//!
//! Typed key constants for the v1 manifest key-value table, plus a
//! read-only snapshot value type returned by the future `DrawerStore`
//! port. Per `GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` §5.9 and §7.8.1.

mod manifest_key;
mod manifest_key_methods;
mod manifest_values;
#[cfg(test)]
mod tests;

pub use self::manifest_key::ManifestKey;
pub use self::manifest_values::ManifestValues;
