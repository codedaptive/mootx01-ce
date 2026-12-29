#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EstateStep {
    Schema, MatrixRecords, RetireLegacyEncryptionOptOut, RefreshManifest,
    PgStorageLayout, PreferenceTableMigration,
    VaultClassBackfill, FactSourceRegradeRepair,
    SearchProjectionBackfill, WholeRecordVacuum, SharedContentReclaim,
    RecallTimeConvergence, SscFactsBackfill, DensePoolingConvergence,
    SpanEncodeBackfill, VectorReclaim, DerivationQualityRankBackfill,
    CanonicalPayloadConvergence, ModelPackagesInstall, TemplateFactReprojection,
    EstateQuiesce, ChildConvergence, CorpusCountsMigration, FlatLayoutAdoption,
    // Built only by the Windows owner-only pass (and tests).
    #[cfg_attr(not(windows), allow(dead_code))]
    OwnerOnlyPrivateFiles,
}

impl EstateStep {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Schema => "schema", Self::MatrixRecords => "matrix-records",
            Self::RetireLegacyEncryptionOptOut => "retire-legacy-encryption-opt-out",
            Self::RefreshManifest => "refresh-manifest",
            Self::PgStorageLayout => "pg-storage-layout", Self::PreferenceTableMigration => "preference-table-migration",
            Self::VaultClassBackfill => "vault-class-backfill",
            Self::FactSourceRegradeRepair => "fact-source-regrade-repair", Self::SearchProjectionBackfill => "search-projection-backfill",
            Self::WholeRecordVacuum => "whole-record-vacuum", Self::SharedContentReclaim => "shared-content-reclaim",
            Self::RecallTimeConvergence => "recall-time-convergence", Self::SscFactsBackfill => "ssc-facts-backfill",
            Self::DensePoolingConvergence => "dense-pooling-convergence", Self::SpanEncodeBackfill => "span-encode-backfill",
            Self::VectorReclaim => "vector-reclaim", Self::DerivationQualityRankBackfill => "derivation-quality-rank-backfill",
            Self::CanonicalPayloadConvergence => "canonical-payload-convergence", Self::ModelPackagesInstall => "model-packages-install",
            Self::TemplateFactReprojection => "template-fact-reprojection", Self::EstateQuiesce => "estate-quiesce",
            Self::ChildConvergence => "child-convergence", Self::CorpusCountsMigration => "corpus-counts-migration",
            Self::FlatLayoutAdoption => "flat-layout-adoption",
            Self::OwnerOnlyPrivateFiles => "owner-only-private-files",
        }
    }
}
