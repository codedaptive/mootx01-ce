//! commands/models/keys.rs — the installer's `fact_extraction` keys seam.

use std::path::Path;

/// The `fact_extraction` keys that select a placed package.
pub type Keys = Box<dyn Fn(&str, &Path) -> Result<Vec<(String, String)>, String>>;
