//! `VaultBridge::export_withholding`: the export that leaves held paths
//! unwritten and unreceipted, and `export_withholding_observing`, the same
//! export handing its projection to the caller before the adapter writes and
//! withholding the paths the caller returns too.

use super::{ExportReport, VaultBridge};
use crate::drawer_mapping::{ms_to_iso8601, ExportProjection};
use crate::error::VaultKitError;
use crate::json_string::json_string;
use crate::lock_coordinator::lock_coordinator;
use crate::vault_adapter::VaultProgress;
use crate::vault_export_scope::VaultExportScope;
use genius_locus_kit::handle::EstateHandle;
use std::collections::HashSet;
use std::path::Path;

impl VaultBridge {
    pub(crate) fn export_withholding(
        &self,
        handle: &EstateHandle,
        vault_path: &Path,
        now: i64,
        scope: VaultExportScope,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<ExportReport, VaultKitError> {
        self.export_withholding_observing(handle, vault_path, now, scope, progress, withholding, &|_| HashSet::new())
    }

    /// As `export_withholding`, and calls `on_projection` once with the
    /// mapping's projection right after it is built and before the adapter
    /// writes anything, as Swift's `onProjection` hand-off. The paths it
    /// returns are withheld with `withholding`: left unwritten, out of
    /// `note_paths`, `notes_exported` and the receipt. Any adapter other than
    /// a `WithholdingVaultAdapter` returns `VaultKitError::AdapterError` when
    /// it returns a path, before anything is written or receipted.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn export_withholding_observing(
        &self,
        handle: &EstateHandle,
        vault_path: &Path,
        now: i64,
        scope: VaultExportScope,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
        on_projection: &dyn Fn(&ExportProjection) -> HashSet<String>,
    ) -> Result<ExportReport, VaultKitError> {
        let withholding_adapter = self.adapter.withholding();
        if withholding_adapter.is_none() && !withholding.is_empty() {
            return Err(refusal());
        }
        let projection = self.mapping.export(&lock_coordinator(&self.coordinator), handle, now, scope)?;
        let returned = on_projection(&projection);
        if withholding_adapter.is_none() && !returned.is_empty() {
            return Err(refusal());
        }
        let withholding: HashSet<String> = withholding.union(&returned).cloned().collect();
        // The adapter fires the progress callback every 100 notes and at the
        // final note.
        match withholding_adapter {
            Some(adapter) => {
                adapter.from_ir_withholding(&projection.notes, vault_path, progress, &withholding)?
            }
            None => self.adapter.vault_adapter().from_ir_with_progress(
                &projection.notes,
                vault_path,
                progress,
            )?,
        }
        // `stable_source_key + ".md"` is each note's vault-relative path: the
        // exact path `ObsidianAdapter` writes the note at.
        // A plain adapter of another format writes its own layout instead
        // (`ExchangeAdapter` writes one JSON export holding every note), so
        // there the list names the notes exported, not files. Held paths and
        // the separately emitted index.md navigation files never enter this
        // receipt, though the adapter saw every note.
        let note_paths: Vec<String> = projection
            .notes
            .iter()
            .map(|note| format!("{}.md", note.stable_source_key))
            .filter(|path| !withholding.contains(path))
            .collect();
        let report = ExportReport {
            notes_exported: note_paths.len(),
            excluded_secret_tier: projection.excluded_secret_tier,
            excluded_private_tier: projection.excluded_private_tier,
            scope,
            note_paths,
        };
        let entry = format!(
            "{{\"operation\":\"vault-export\",\"scope\":\"{}\",\"destination\":{},\"notesExported\":{},\"excludedSecretTier\":{},\"excludedPrivateTier\":{},\"occurredAt\":\"{}\"}}",
            report.scope.as_str(),
            json_string(&vault_path.display().to_string()),
            report.notes_exported,
            report.excluded_secret_tier,
            report.excluded_private_tier,
            ms_to_iso8601(now),
        );
        self.write_receipt(&lock_coordinator(&self.coordinator), &entry, handle, now)?;
        Ok(report)
    }
}

/// The refusal of an adapter that cannot withhold paths, given some to withhold.
fn refusal() -> VaultKitError {
    VaultKitError::AdapterError("This vault adapter cannot withhold paths, so the export is refused".to_owned())
}
