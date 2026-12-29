//! `V2DataMobilityOperation`: the data-mobility operations.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2DataMobilityOperation {
    Reindex,
    ReclassifyFdc,
    PalaceImport,
    JsonImport,
    FileDataset,
    DatasetQuery,
    DatasetStats,
    VaultExport,
    VaultImport,
    VaultStatus,
    VaultReconcile,
    VaultJob,
}
