//! `V2DataMobilityLower`: the direct lower-kit boundary.

use super::{
    V2DataMobilityAdmission, V2DatasetFiled, V2DatasetQueryRequest, V2DatasetQueryResult, V2DatasetStatsRequest,
    V2DatasetStatsResult, V2FileDatasetRequest, V2ImportLowerError, V2JsonImportLowerError, V2JsonImportReport,
    V2JsonImportRequest, V2PalaceImportReport, V2PalaceImportRequest, V2ReclassifyFdcLowerError, V2ReclassifyFdcReport,
    V2ReclassifyFdcRequest, V2ReindexRequest, V2ReindexState, V2VaultExportRequest, V2VaultExportResult,
    V2VaultImportRequest, V2VaultImportResult, V2VaultJobRequest, V2VaultJobResult, V2VaultReconcileLowerError,
    V2VaultReconcileRequest, V2VaultReconcileResult, V2VaultStatusRequest, V2VaultStatusResult,
};

/// Direct lower-kit boundary.  A production adapter may use coordinator,
/// VaultKit, and DatasetStore calls, but must never delegate to a
/// runner or interpret rendered result text.  A lower failure carries its
/// cause, a short text naming the failed step; the reply site writes it to
/// stderr and never puts it on the wire.  Every such failure, an unknown
/// vault job included, maps to the same operational refusal, so the reply is
/// no existence oracle; the exceptions are the typed classes JSON import
/// (`V2JsonImportLowerError`), palace and vault import
/// (`V2ImportLowerError`), vault reconcile
/// (`V2VaultReconcileLowerError::ManifestMissing`) and the learned scorer
/// (`V2ReclassifyFdcLowerError::Refused`) report.
pub trait V2DataMobilityLower: Send + Sync {
    fn reindex(&self, admission: &V2DataMobilityAdmission, request: &V2ReindexRequest) -> Result<V2ReindexState, String>;
    fn reclassify_fdc(&self, admission: &V2DataMobilityAdmission, request: &V2ReclassifyFdcRequest) -> Result<V2ReclassifyFdcReport, V2ReclassifyFdcLowerError>;
    fn palace_import(&self, admission: &V2DataMobilityAdmission, request: &V2PalaceImportRequest) -> Result<V2PalaceImportReport, V2ImportLowerError>;
    fn json_import(&self, admission: &V2DataMobilityAdmission, request: &V2JsonImportRequest) -> Result<V2JsonImportReport, V2JsonImportLowerError>;
    fn file_dataset(&self, admission: &V2DataMobilityAdmission, request: &V2FileDatasetRequest) -> Result<V2DatasetFiled, String>;
    fn dataset_query(&self, admission: &V2DataMobilityAdmission, request: &V2DatasetQueryRequest) -> Result<V2DatasetQueryResult, String>;
    fn dataset_stats(&self, admission: &V2DataMobilityAdmission, request: &V2DatasetStatsRequest) -> Result<V2DatasetStatsResult, String>;
    fn vault_export(&self, admission: &V2DataMobilityAdmission, request: &V2VaultExportRequest) -> Result<V2VaultExportResult, String>;
    fn vault_import(&self, admission: &V2DataMobilityAdmission, request: &V2VaultImportRequest) -> Result<V2VaultImportResult, V2ImportLowerError>;
    fn vault_status(&self, admission: &V2DataMobilityAdmission, request: &V2VaultStatusRequest) -> Result<V2VaultStatusResult, String>;
    fn vault_reconcile(&self, admission: &V2DataMobilityAdmission, request: &V2VaultReconcileRequest) -> Result<V2VaultReconcileResult, V2VaultReconcileLowerError>;
    fn vault_job(&self, admission: &V2DataMobilityAdmission, request: &V2VaultJobRequest) -> Result<V2VaultJobResult, String>;
}
