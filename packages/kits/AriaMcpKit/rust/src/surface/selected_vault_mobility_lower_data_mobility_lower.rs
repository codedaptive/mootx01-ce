//! `SelectedVaultMobilityLower`'s `V2DataMobilityLower` implementation.
//!
//! Past 150 lines: one trait implementation, which Rust cannot split across
//! files without a logic edit.

use super::*;

impl crate::v2::data_mobility::V2DataMobilityLower for SelectedVaultMobilityLower<'_> {
    fn reindex(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2ReindexRequest,
    ) -> Result<crate::v2::data_mobility::V2ReindexState, String> {
        crate::v2::data_mobility::V2DataMobilityLower::reindex(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn reclassify_fdc(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2ReclassifyFdcRequest,
    ) -> Result<crate::v2::data_mobility::V2ReclassifyFdcReport, crate::v2::data_mobility::V2ReclassifyFdcLowerError> {
        crate::v2::data_mobility::V2DataMobilityLower::reclassify_fdc(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::with_live_grant(
                self.registry, self.live_grant), admission, request,
        )
    }

    fn palace_import(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2PalaceImportRequest,
    ) -> Result<crate::v2::data_mobility::V2PalaceImportReport, crate::v2::data_mobility::V2ImportLowerError> {
        crate::v2::data_mobility::V2DataMobilityLower::palace_import(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn json_import(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2JsonImportRequest,
    ) -> Result<crate::v2::data_mobility::V2JsonImportReport, crate::v2::data_mobility::V2JsonImportLowerError> {
        crate::v2::data_mobility::V2DataMobilityLower::json_import(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn file_dataset(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2FileDatasetRequest,
    ) -> Result<crate::v2::data_mobility::V2DatasetFiled, String> {
        crate::v2::data_mobility::V2DataMobilityLower::file_dataset(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn dataset_query(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2DatasetQueryRequest,
    ) -> Result<crate::v2::data_mobility::V2DatasetQueryResult, String> {
        crate::v2::data_mobility::V2DataMobilityLower::dataset_query(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn dataset_stats(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2DatasetStatsRequest,
    ) -> Result<crate::v2::data_mobility::V2DatasetStatsResult, String> {
        crate::v2::data_mobility::V2DataMobilityLower::dataset_stats(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn vault_export(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2VaultExportRequest,
    ) -> Result<crate::v2::data_mobility::V2VaultExportResult, String> {
        let scope = match request.scope.as_deref() {
            Some(scope) => vault_kit::VaultExportScope::from_str(scope)
                .ok_or_else(|| format!("vault scope {scope:?} is not a known scope"))?,
            None => vault_kit::VaultExportScope::default(),
        };
        let launch = crate::vault_tools::launch_export(
            &Self::direct_args(admission), self.registry, Path::new(&request.vault_path),
            scope, self.ledger,
        ).map_err(|error| format!("launch_export: {error:?}"))?;
        Ok(crate::v2::data_mobility::V2VaultExportResult {
            job_id: launch.job_id,
            vault: launch.vault_path,
            scope: launch.scope.unwrap_or_else(|| "exportable".to_owned()),
            datasets_exported: u64::try_from(launch.datasets_processed).ok().filter(|count| *count > 0),
            warnings: (!launch.warnings.is_empty()).then_some(launch.warnings),
        })
    }

    fn vault_import(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2VaultImportRequest,
    ) -> Result<crate::v2::data_mobility::V2VaultImportResult, crate::v2::data_mobility::V2ImportLowerError> {
        use crate::v2::data_mobility::V2ImportLowerError::Unavailable;
        let mut args = Self::direct_args(admission);
        if let Some(mode) = &request.mode {
            args.insert("mode".to_owned(), JsonValue::String(mode.clone()));
        }
        let launch = crate::vault_tools::launch_import(
            &args, self.registry, Path::new(&request.vault_path), self.ledger,
        ).map_err(|error| match error {
            crate::vault_tools::LaunchImportError::Refused(refusal) => {
                Unavailable(format!("launch_import: {}", refusal.message))
            }
            crate::vault_tools::LaunchImportError::Bridge { step, failure } => {
                crate::v2::data_mobility_lower::vault_import_lower_error(
                    &failure, format!("launch_import: vault_import: {step} failed: {failure}"),
                )
            }
        })?;
        let crate::vault_tools::VaultJobResult::Imported(report) = launch.result else {
            return Err(Unavailable("launch_import returned an export result".to_owned()));
        };
        Ok(crate::v2::data_mobility::V2VaultImportResult {
            job_id: launch.job_id,
            vault: launch.vault_path,
            note_count: u64::try_from(launch.note_count.unwrap_or(0))
                .map_err(|_| Unavailable("note_count out of u64 range".to_owned()))?,
            status: "complete".to_owned(),
            drawers_written: u64::try_from(report.drawers_written).ok(),
            drawers_updated: u64::try_from(report.drawers_updated).ok(),
            items_skipped: u64::try_from(report.items_skipped).ok(),
            tunnels_created: u64::try_from(report.tunnels_created).ok(),
            fdc_classified: u64::try_from(report.fdc_classified).ok(),
            fdc_unclassified: u64::try_from(report.fdc_unclassified).ok(),
            datasets_imported: u64::try_from(launch.datasets_processed).ok().filter(|count| *count > 0),
            warnings: (!launch.warnings.is_empty()).then_some(launch.warnings),
        })
    }

    fn vault_status(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2VaultStatusRequest,
    ) -> Result<crate::v2::data_mobility::V2VaultStatusResult, String> {
        crate::v2::data_mobility::V2DataMobilityLower::vault_status(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn vault_reconcile(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2VaultReconcileRequest,
    ) -> Result<crate::v2::data_mobility::V2VaultReconcileResult, crate::v2::data_mobility::V2VaultReconcileLowerError> {
        crate::v2::data_mobility::V2DataMobilityLower::vault_reconcile(
            &crate::v2::data_mobility_lower::DirectDataMobilityLower::new(self.registry), admission, request,
        )
    }

    fn vault_job(
        &self,
        _: &crate::v2::data_mobility::V2DataMobilityAdmission,
        request: &crate::v2::data_mobility::V2VaultJobRequest,
    ) -> Result<crate::v2::data_mobility::V2VaultJobResult, String> {
        let snapshot = self.ledger.snapshot(request.job_id)
            .ok_or_else(|| format!("unknown vault job {}", request.job_id))?;
        let terminal = match snapshot.result {
            crate::vault_tools::VaultJobResult::Imported(result) => {
                crate::v2::data_mobility::V2VaultJobTerminal::Imported {
                    drawers_written: job_count(result.drawers_written, "drawers_written")?,
                    drawers_updated: job_count(result.drawers_updated, "drawers_updated")?,
                    items_skipped: job_count(result.items_skipped, "items_skipped")?,
                    tunnels_created: job_count(result.tunnels_created, "tunnels_created")?,
                    fdc_classified: job_count(result.fdc_classified, "fdc_classified")?,
                    fdc_unclassified: job_count(result.fdc_unclassified, "fdc_unclassified")?,
                    drawers_skipped_unchanged: job_count(result.drawers_skipped_unchanged, "drawers_skipped_unchanged")?,
                    drawers_skipped_tombstoned: job_count(result.drawers_skipped_tombstoned, "drawers_skipped_tombstoned")?,
                }
            }
            crate::vault_tools::VaultJobResult::Exported(result) => {
                crate::v2::data_mobility::V2VaultJobTerminal::Exported {
                    note_count: job_count(result.note_count, "note_count")?,
                    exported_at: result.exported_at,
                }
            }
        };
        Ok(crate::v2::data_mobility::V2VaultJobResult {
            job_id: snapshot.job_id,
            kind: match snapshot.kind {
                crate::vault_tools::VaultJobKind::Import => "import",
                crate::vault_tools::VaultJobKind::Export => "export",
            }.to_owned(),
            vault: snapshot.vault_path,
            status: "complete".to_owned(),
            elapsed_millis: snapshot.elapsed_millis,
            terminal: Some(terminal),
        })
    }
}

/// A finished job's count as a `u64`, or the cause naming `field`.
fn job_count<T: TryInto<u64>>(value: T, field: &str) -> Result<u64, String> {
    value.try_into().map_err(|_| format!("{field} out of u64 range"))
}
