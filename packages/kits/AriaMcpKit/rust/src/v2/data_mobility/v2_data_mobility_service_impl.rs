//! `impl V2DataMobilityService`: the twelve operations.

use uuid::Uuid;

use super::{
    V2DataMobilityAdmission, V2DataMobilityAuthority, V2DataMobilityError, V2DataMobilityLower,
    V2DataMobilityOperation, V2DataMobilityResult, V2DataMobilityService, V2DatasetQueryRequest,
    V2DatasetStatsRequest, V2FdcReclassifyMode, V2FileDatasetRequest, V2ImportLowerError, V2JsonImportLowerError,
    V2JsonImportRequest, V2PalaceImportRequest, V2ReclassifyFdcLowerError, V2ReclassifyFdcRequest, V2ReindexRequest, V2ScoredRefusal,
    V2VaultExportRequest, V2VaultImportRequest, V2VaultJobRequest, V2VaultReconcileLowerError,
    V2VaultReconcileRequest, V2VaultStatusRequest,
};

impl<A: V2DataMobilityAuthority, L: V2DataMobilityLower> V2DataMobilityService<A, L> {
    fn admitted(&self, operation: V2DataMobilityOperation, estate_id: Option<Uuid>) -> Result<V2DataMobilityAdmission, V2DataMobilityError> { self.authority.admit(operation, estate_id).map_err(V2DataMobilityError::Unavailable) }
    fn finish(&self, admission: V2DataMobilityAdmission, operation: V2DataMobilityOperation, result: V2DataMobilityResult) -> Result<V2DataMobilityResult, V2DataMobilityError> { self.authority.revalidate(&admission).map_err(|_| V2DataMobilityError::OutcomeUnverified(operation))?; Ok(result) }
    pub fn reindex(&self, r: V2ReindexRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::Reindex,r.estate_id)?; let v=self.lower.reindex(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::Reindex,V2DataMobilityResult::Reindex(v)) }
    /// A scorer dry run that carries selections, and a scorer apply that names
    /// one source under two selections (the reply joins its changes to the
    /// selections by source id alone), are refused before the lower runs. The
    /// lower's own scorer refusals keep their reason; every other lower
    /// failure is `Unavailable`, carrying its cause.
    pub fn reclassify_fdc(&self, r: V2ReclassifyFdcRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> {
        let a = self.admitted(V2DataMobilityOperation::ReclassifyFdc, r.estate_id)?;
        if r.mode == V2FdcReclassifyMode::Scorer {
            if !r.apply && !r.selections.is_empty() {
                return Err(V2DataMobilityError::Scored(V2ScoredRefusal::DryRunSelections));
            }
            let sources: std::collections::BTreeSet<_> = r.selections.iter().map(|selection| &selection.source_id).collect();
            if r.apply && sources.len() != r.selections.len() {
                return Err(V2DataMobilityError::Scored(V2ScoredRefusal::DuplicateSource));
            }
        }
        let v = self.lower.reclassify_fdc(&a, &r).map_err(|error| match error {
            V2ReclassifyFdcLowerError::Refused(refusal) => V2DataMobilityError::Scored(refusal),
            V2ReclassifyFdcLowerError::Unavailable(cause) => V2DataMobilityError::Unavailable(cause),
        })?;
        self.finish(a, V2DataMobilityOperation::ReclassifyFdc, V2DataMobilityResult::ReclassifyFdc(v))
    }
    pub fn palace_import(&self, r: V2PalaceImportRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> {
        let a=self.admitted(V2DataMobilityOperation::PalaceImport,r.estate_id)?;
        let v=self.lower.palace_import(&a,&r).map_err(|error| match error {
            V2ImportLowerError::Unavailable(cause) => V2DataMobilityError::Unavailable(cause),
            V2ImportLowerError::Storage { refusal, cause } => V2DataMobilityError::Storage { refusal, cause },
        })?;
        self.finish(a,V2DataMobilityOperation::PalaceImport,V2DataMobilityResult::PalaceImport(v))
    }
    pub fn json_import(&self, r: V2JsonImportRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> {
        let a=self.admitted(V2DataMobilityOperation::JsonImport,r.estate_id)?;
        let v=self.lower.json_import(&a,&r).map_err(|error| match error {
            V2JsonImportLowerError::Unavailable(cause) => V2DataMobilityError::Unavailable(cause),
            V2JsonImportLowerError::InvalidSeed(message) => V2DataMobilityError::InvalidArgument(message),
            V2JsonImportLowerError::Storage { refusal, cause } => V2DataMobilityError::Storage { refusal, cause },
        })?;
        self.finish(a,V2DataMobilityOperation::JsonImport,V2DataMobilityResult::JsonImport(v))
    }
    pub fn file_dataset(&self, r: V2FileDatasetRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::FileDataset,r.estate_id)?; let v=self.lower.file_dataset(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::FileDataset,V2DataMobilityResult::DatasetFiled(v)) }
    pub fn dataset_query(&self, r: V2DatasetQueryRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::DatasetQuery,r.estate_id)?; let v=self.lower.dataset_query(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::DatasetQuery,V2DataMobilityResult::DatasetQuery(v)) }
    pub fn dataset_stats(&self, r: V2DatasetStatsRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::DatasetStats,r.estate_id)?; let v=self.lower.dataset_stats(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::DatasetStats,V2DataMobilityResult::DatasetStats(v)) }
    pub fn vault_export(&self, r: V2VaultExportRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::VaultExport,r.estate_id)?; let v=self.lower.vault_export(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::VaultExport,V2DataMobilityResult::VaultExport(v)) }
    pub fn vault_import(&self, r: V2VaultImportRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> {
        let a=self.admitted(V2DataMobilityOperation::VaultImport,r.estate_id)?;
        let v=self.lower.vault_import(&a,&r).map_err(|error| match error {
            V2ImportLowerError::Unavailable(cause) => V2DataMobilityError::Unavailable(cause),
            V2ImportLowerError::Storage { refusal, cause } => V2DataMobilityError::Storage { refusal, cause },
        })?;
        self.finish(a,V2DataMobilityOperation::VaultImport,V2DataMobilityResult::VaultImport(v))
    }
    pub fn vault_status(&self, r: V2VaultStatusRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::VaultStatus,None)?; let v=self.lower.vault_status(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::VaultStatus,V2DataMobilityResult::VaultStatus(v)) }
    pub fn vault_reconcile(&self, r: V2VaultReconcileRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::VaultReconcile,r.estate_id)?; let v=self.lower.vault_reconcile(&a,&r).map_err(|error| match error {
        V2VaultReconcileLowerError::ManifestMissing => V2DataMobilityError::VaultManifestMissing,
        V2VaultReconcileLowerError::Unavailable(cause) => V2DataMobilityError::Unavailable(cause),
    })?; self.finish(a,V2DataMobilityOperation::VaultReconcile,V2DataMobilityResult::VaultReconcile(v)) }
    pub fn vault_job(&self, r: V2VaultJobRequest) -> Result<V2DataMobilityResult, V2DataMobilityError> { let a=self.admitted(V2DataMobilityOperation::VaultJob,None)?; let v=self.lower.vault_job(&a,&r).map_err(V2DataMobilityError::Unavailable)?; self.finish(a,V2DataMobilityOperation::VaultJob,V2DataMobilityResult::VaultJob(v)) }
}
