//! `VaultLifecycleRequest`: the decoded vault and data-mobility operations of the selected v2 surface.

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum VaultLifecycleRequest {
    Reindex(crate::v2::data_mobility::V2ReindexRequest),
    ReclassifyFdc(crate::v2::data_mobility::V2ReclassifyFdcRequest),
    PalaceImport(crate::v2::data_mobility::V2PalaceImportRequest),
    JsonImport(crate::v2::data_mobility::V2JsonImportRequest),
    FileDataset(crate::v2::data_mobility::V2FileDatasetRequest),
    DatasetQuery(crate::v2::data_mobility::V2DatasetQueryRequest),
    DatasetStats(crate::v2::data_mobility::V2DatasetStatsRequest),
    Export(crate::v2::data_mobility::V2VaultExportRequest),
    Import(crate::v2::data_mobility::V2VaultImportRequest),
    Status(crate::v2::data_mobility::V2VaultStatusRequest),
    Reconcile(crate::v2::data_mobility::V2VaultReconcileRequest),
    Job(crate::v2::data_mobility::V2VaultJobRequest),
}
