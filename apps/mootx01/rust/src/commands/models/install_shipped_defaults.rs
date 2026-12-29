//! commands/models/install_shipped_defaults.rs — the upgrade step's work: the shipped manifest's defaults.

use std::path::Path;

use super::{InstallOutcome, ModelPackageInstaller, ModelsManifest};

/// The upgrade step's work: install every default package of the manifest
/// shipped beside `executable` with `installer`. With no manifest shipped it
/// reports so and succeeds. Returns whether every package installed, was
/// already installed or is for a runtime this port does not install, and the
/// lines to print. Twin
/// of Swift `ModelsCommand.installShippedDefaults`.
pub fn install_shipped_defaults(installer: &ModelPackageInstaller, executable: &Path) -> (bool, Vec<String>) {
    let manifest_path = ModelsManifest::default_path(executable);
    if !manifest_path.exists() { return (true, vec!["✓ model packages: no models manifest".into()]); }
    let manifest = match ModelsManifest::load(&manifest_path.display().to_string()) {
        Ok(manifest) => manifest,
        Err(reason) => return (false, vec![format!("✗ model packages: the models manifest is refused: {reason}")]),
    };
    let outcomes = installer.install_defaults(&manifest);
    if outcomes.is_empty() { return (true, vec!["✓ model packages: the models manifest names no default package".into()]); }
    (outcomes.iter().all(InstallOutcome::succeeded), installer.lines_after_defaults(&outcomes, &manifest))
}
