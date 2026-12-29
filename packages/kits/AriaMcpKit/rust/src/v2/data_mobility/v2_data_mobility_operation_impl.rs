//! `impl V2DataMobilityOperation`: each operation's tool name.

use super::{
    V2DataMobilityOperation, DATASET_QUERY_TOOL, DATASET_STATS_TOOL, FILE_DATASET_TOOL, JSON_IMPORT_TOOL,
    PALACE_IMPORT_TOOL, RECLASSIFY_FDC_TOOL, REINDEX_TOOL, VAULT_EXPORT_TOOL, VAULT_IMPORT_TOOL, VAULT_JOB_TOOL,
    VAULT_RECONCILE_TOOL, VAULT_STATUS_TOOL,
};

impl V2DataMobilityOperation {
    pub const fn tool_name(self) -> &'static str {
        match self {
            Self::Reindex => REINDEX_TOOL,
            Self::ReclassifyFdc => RECLASSIFY_FDC_TOOL,
            Self::PalaceImport => PALACE_IMPORT_TOOL,
            Self::JsonImport => JSON_IMPORT_TOOL,
            Self::FileDataset => FILE_DATASET_TOOL,
            Self::DatasetQuery => DATASET_QUERY_TOOL,
            Self::DatasetStats => DATASET_STATS_TOOL,
            Self::VaultExport => VAULT_EXPORT_TOOL,
            Self::VaultImport => VAULT_IMPORT_TOOL,
            Self::VaultStatus => VAULT_STATUS_TOOL,
            Self::VaultReconcile => VAULT_RECONCILE_TOOL,
            Self::VaultJob => VAULT_JOB_TOOL,
        }
    }
}
