//! commands/models/installer.rs — this port's installer.

use std::path::Path;

use super::{system_fetch, ModelPackageInstaller, PORT_RUNTIMES};

pub fn installer(settings_dir: &Path) -> ModelPackageInstaller {
    ModelPackageInstaller {
        settings_dir: settings_dir.to_path_buf(),
        runtimes: PORT_RUNTIMES.iter().map(|r| r.to_string()).collect(),
        validate: Box::new(|kind, directory, selector|
            aria_mcp::process_model_runtime::validate_installed_package(kind, directory, selector)),
        keys: Box::new(|kind, directory| aria_mcp::process_model_runtime::installed_package_keys(kind, directory)),
        fetch: Box::new(system_fetch),
        rename: Box::new(|from, to| std::fs::rename(from, to)),
        compile: None,
    }
}
