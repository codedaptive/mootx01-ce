//! `ConfigurationOverrideReset`: the guard that clears the estate catalog's
//! configuration-directory override when a test ends.

use genius_locus_kit::EstateCatalog;

/// Clears `EstateCatalog`'s configuration-directory override on drop, so a test
/// that points the catalog at a scratch directory leaves no override behind,
/// even on panic.
pub struct ConfigurationOverrideReset;

impl Drop for ConfigurationOverrideReset {
    fn drop(&mut self) { EstateCatalog::set_configuration_directory_override(None); }
}
