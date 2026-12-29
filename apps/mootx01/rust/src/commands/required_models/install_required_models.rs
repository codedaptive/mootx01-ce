use std::path::{Path, PathBuf};

use super::models::CompilePackage;
use super::{install_required_models_with, packages, repo, RequiredModels, SystemGitHubAccess, THIS_PLATFORM};

pub fn install_required_models(models_dir: &Path, payload_dirs: Vec<PathBuf>, settings_dir: &Path, compile: Option<CompilePackage>) -> bool {
    let packages = match packages(THIS_PLATFORM) {
        Ok(packages) => packages,
        Err(reason) => {
            println!("  ✗ required models: the list is refused: {reason}");
            return false;
        }
    };
    let installer = RequiredModels {
        models_dir: models_dir.to_path_buf(), payload_dirs, repo: repo(), fetch: Box::new(super::models::system_fetch),
        github: Box::new(SystemGitHubAccess),
    };
    install_required_models_with(&installer, &packages, settings_dir, compile.as_ref())
}
