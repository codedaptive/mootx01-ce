//! The `Debug` of `LoadedInstallKey`, with the key bytes redacted.

use crate::LoadedInstallKey;
use std::fmt;

/// Redacts the key bytes: this crate's errors and logs never carry key
/// material, and a derived `Debug` would print them on the first `{:?}`.
impl fmt::Debug for LoadedInstallKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedInstallKey")
            .field("key", &format_args!("<{} bytes redacted>", self.key.len()))
            .field("source", &self.source)
            .finish()
    }
}
