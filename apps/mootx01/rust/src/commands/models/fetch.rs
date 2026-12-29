//! commands/models/fetch.rs — the installer's fetch seam.

use std::path::Path;

use super::FetchError;

/// Copy the tarball at the URL to the file, refusing one past the byte cap.
pub type Fetch = Box<dyn Fn(&str, &Path, u64) -> Result<(), FetchError>>;
