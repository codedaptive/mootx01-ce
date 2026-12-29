import Foundation

extension UpgradeCommand {
    enum EstateStep: String, Equatable, CaseIterable, Sendable {
        case schema
        case matrixRecords = "matrix-records"
        case retireLegacyEncryptionOptOut = "retire-legacy-encryption-opt-out"
        case refreshManifest = "refresh-manifest"
        case pgStorageLayout = "pg-storage-layout"
        case preferenceTableMigration = "preference-table-migration"
        case vaultClassBackfill = "vault-class-backfill"
        case factSourceRegradeRepair = "fact-source-regrade-repair"
        case searchProjectionBackfill = "search-projection-backfill"
        case wholeRecordVacuum = "whole-record-vacuum"
        case sharedContentReclaim = "shared-content-reclaim"
        case recallTimeConvergence = "recall-time-convergence"
        case sscFactsBackfill = "ssc-facts-backfill"
        case densePoolingConvergence = "dense-pooling-convergence"
        case spanEncodeBackfill = "span-encode-backfill"
        case vectorReclaim = "vector-reclaim"
        case derivationQualityRankBackfill = "derivation-quality-rank-backfill"
        case canonicalPayloadConvergence = "canonical-payload-convergence"
        case modelPackagesInstall = "model-packages-install"
        case templateFactReprojection = "template-fact-reprojection"
        case estateQuiesce = "estate-quiesce"
        case childConvergence = "child-convergence"
        case flatLayoutAdoption = "flat-layout-adoption"
    }
}
