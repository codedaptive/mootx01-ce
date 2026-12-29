// installed_share/mootai_executable.rs — the mootai executable beside the install.

use super::install_dir;
use std::path::{Path, PathBuf};

/// The mootai executable an install places beside the product's
/// executables, `<install dir>/mootai`: the model worker program
/// (MODELRUNTIMEKIT_SPEC § "The model worker program, mootai") every
/// product process runs its models in. Because the daemon provider bundle
/// resolves to the directory holding its `.app`, the daemon provider and
/// the CLI resolve the same mootai. On Windows the leaf is `mootai.exe`;
/// everywhere else it is the bare `mootai`.
pub fn mootai_executable(executable: &Path) -> PathBuf {
    install_dir(executable).join(if cfg!(windows) { "mootai.exe" } else { "mootai" })
}
