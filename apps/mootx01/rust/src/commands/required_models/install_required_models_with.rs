use std::path::Path;

use super::models::CompilePackage;
use super::{compile_line, model_notices, write_recall_compression, Outcome, Package, RequiredModels};
use crate::commands::shipped_models_manifest;

pub fn install_required_models_with(installer: &RequiredModels, packages: &[Package], settings_dir: &Path,
    compile: Option<&CompilePackage>) -> bool {
    println!("Required models ({}):", installer.models_dir.display());
    let outcomes = installer.ensure_all(packages);
    for outcome in &outcomes { println!("  {}", compile_line(outcome, &installer.models_dir, compile)); }
    for (package, _) in packages.iter().zip(&outcomes).filter(|(_, outcome)| outcome.succeeded()) {
        for line in write_recall_compression(package, &installer.models_dir.join(&package.id), settings_dir) {
            println!("  {line}");
        }
    }
    println!("  {}", model_notices::place(&installer.models_dir, &installer.payload_dirs)
        .line(model_notices::FILE_NAME, model_notices::MISSING_DETAIL));
    println!("  {}", shipped_models_manifest::place(&installer.models_dir, &installer.payload_dirs)
        .line(shipped_models_manifest::FILE_NAME, ""));
    outcomes.iter().all(Outcome::succeeded)
}
