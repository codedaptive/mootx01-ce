//! commands/models/model_package_installer.rs — the installer for one settings directory and the runtimes it
//! installs.

use std::path::PathBuf;

use super::{CompilePackage, Fetch, Keys, Rename, Validate};

pub struct ModelPackageInstaller {
    pub settings_dir: PathBuf,
    pub runtimes: Vec<String>,
    pub validate: Validate,
    pub keys: Keys,
    pub fetch: Fetch,
    pub rename: Rename,
    pub compile: Option<CompilePackage>,
}
