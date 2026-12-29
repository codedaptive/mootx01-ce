//! commands/models/validate.rs — the installer's validation seam.

use std::path::Path;

/// The activation's validation of a placed package (kind, directory, finder
/// package for a judge); for an extractor it returns the weights ID its
/// export receipt states. A base or adapter returns the bare weights digest:
/// `checkpoint_sha256` for a base, the sha256 of `adapter.safetensors` for an adapter.
pub type Validate = Box<dyn Fn(&str, &Path, Option<&Path>) -> Result<Option<String>, String>>;
