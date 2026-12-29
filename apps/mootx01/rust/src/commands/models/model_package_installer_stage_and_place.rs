//! commands/models/model_package_installer_stage_and_place.rs — `ModelPackageInstaller::stage_and_place`: fetch,
//! check, extract, validate and place one package.

use std::path::Path;
use std::process::Command;

use model_runtime_kit::InstalledModelPackage;

use super::refusal::Refusal;
use super::{maximum_archive_bytes, normalize_modes, validate_member_types, InstallOutcome, ManifestEntry, ModelPackageInstaller};

impl ModelPackageInstaller {
    /// Fetch, check, extract, validate and place one package; the caller
    /// removes `tarball`, `staging` and `replaced` afterwards, except a
    /// `replaced` the refusal says to keep.
    pub(super) fn stage_and_place(&self, entry: &ManifestEntry, selector: Option<&Path>, tarball: &Path, staging: &Path,
                       replaced: &Path, target: &Path) -> Result<InstallOutcome, Refusal> {
        (self.fetch)(&entry.url, tarball, maximum_archive_bytes(&entry.files))?;
        let digest = crate::core::release::sha256_hex(tarball).map_err(|e| format!("the tarball is unreadable: {e}"))?;
        if digest != entry.sha256 {
            return Err(format!("the tarball's sha256 {digest} differs from the manifest's {}", entry.sha256).into());
        }
        crate::core::release::validate_tarball_members(tarball).map_err(|e| e.to_string())?;
        validate_member_types(tarball)?;
        std::fs::create_dir(staging).map_err(|e| format!("the staging directory could not be created: {e}"))?;
        let out = Command::new("tar").arg("-xzf").arg(tarball).arg("-C").arg(staging).output()
            .map_err(|e| format!("cannot run tar: {e}"))?;
        // The archive's modes are its author's: one with a read-only directory
        // would otherwise defeat the staging directory's removal.
        normalize_modes(staging)?;
        if !out.status.success() { return Err(format!("tar exited with status {}", out.status).into()); }
        let record_path = staging.join(model_runtime_kit::INSTALLED_PACKAGE_FILE);
        if std::fs::symlink_metadata(&record_path).is_ok() {
            return Err(format!("the tarball holds {}, which only the installer writes", model_runtime_kit::INSTALLED_PACKAGE_FILE).into());
        }
        let record = InstalledModelPackage::new(&entry.id, &entry.kind, &entry.runtime, &entry.sha256, &entry.weights_id,
            entry.files.clone())?;
        std::fs::write(&record_path, record.to_bytes()).map_err(|e| format!("the install record could not be written: {e}"))?;
        record.verify(staging)?;
        let validated_weights = (self.validate)(&entry.kind, staging, selector)
            .map_err(|reason| format!("the package does not validate: {reason}"))?;
        if entry.kind == "extractor" {
            if let Some(stated) = validated_weights.filter(|stated| *stated != entry.weights_id) {
                return Err(format!("the export receipt's weights_id {stated} differs from the manifest's {}",
                    entry.weights_id).into());
            }
        } else if matches!(entry.kind.as_str(), "base" | "adapter") {
            if let Some(stated) = validated_weights.filter(|stated| stated != entry.weights_digest()) {
                return Err(format!("the package's weights digest {stated} differs from the manifest's weights_id {}",
                    entry.weights_id).into());
            }
        }
        let keys = (self.keys)(&entry.kind, target)?;
        // Rename into place: an earlier package is moved aside first. If the
        // rename or the keys fail, the new package goes back to staging and the
        // earlier one is restored, so a refused install leaves the package and
        // the keys as they were; if the earlier one cannot be put back it is
        // kept at `replaced` and the refusal names it.
        let had_earlier = std::fs::symlink_metadata(target).is_ok();
        if had_earlier {
            (self.rename)(target, replaced).map_err(|e| format!("the earlier package could not be moved aside: {e}"))?;
        }
        let restore = |reason: String| -> Refusal {
            if had_earlier {
                if let Err(error) = (self.rename)(replaced, target) {
                    return Refusal { reason: format!("{reason}; the earlier package could not be restored and is kept at {}: {error}",
                        replaced.display()), keep_replaced: true };
                }
            }
            reason.into()
        };
        if let Err(error) = (self.rename)(staging, target) {
            return Err(restore(format!("the package could not be placed: {error}")));
        }
        if let Err(reason) = self.write_keys(&keys) {
            if let Err(error) = (self.rename)(target, staging) {
                return Err(Refusal { reason: format!("{reason}; the new package could not be withdrawn from {}: {error}{}", target.display(),
                    if had_earlier { format!("; the earlier package is kept at {}", replaced.display()) } else { String::new() }),
                    keep_replaced: had_earlier });
            }
            return Err(restore(reason));
        }
        Ok(InstallOutcome::Installed { id: entry.id.clone(), directory: target.to_path_buf(), weights_id: record.weights_id })
    }
}
