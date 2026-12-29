//! `V2DataMobilityResult`: the typed result of one data-mobility operation.

use super::{
    V2DatasetFiled, V2DatasetQueryResult, V2DatasetStatsResult, V2JsonImportReport, V2PalaceImportReport,
    V2ReclassifyFdcReport, V2ReindexState, V2VaultExportResult, V2VaultImportResult, V2VaultJobResult,
    V2VaultReconcileResult, V2VaultStatusResult,
};

#[derive(Debug, Clone, PartialEq)]
pub enum V2DataMobilityResult {
    Reindex(V2ReindexState), ReclassifyFdc(V2ReclassifyFdcReport), PalaceImport(V2PalaceImportReport), JsonImport(V2JsonImportReport),
    DatasetFiled(V2DatasetFiled), DatasetQuery(V2DatasetQueryResult), DatasetStats(V2DatasetStatsResult), VaultExport(V2VaultExportResult),
    VaultImport(V2VaultImportResult), VaultStatus(V2VaultStatusResult), VaultReconcile(V2VaultReconcileResult), VaultJob(V2VaultJobResult),
}
