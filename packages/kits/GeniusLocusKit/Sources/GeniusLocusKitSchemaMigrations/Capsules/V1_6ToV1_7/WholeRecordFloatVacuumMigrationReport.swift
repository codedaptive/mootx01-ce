#if GLK_MIGRATION_V1_6_TO_V1_7
// GLK estate-format 1.6 → 1.7 migration capsule.
//
// The whole-record dense float lane is not in the default build
// (GENIUSLOCUSKIT_SPEC 3.6.0). A populated estate carries the rows the lane
// wrote: one `vectors` row of kind 1 (a float32 payload at vector_index 1)
// per indexed unit and model, and `hnsw_graph` rows for the float lane's
// approximate index. Nothing in the default build reads either.
// `reconcileConfiguredProviders` would re-create the CorpusKit representation
// claim on vector_index 1 without this capsule.
//
// What the capsule does (SYNAPSEKIT_SPEC `reclaimWholeRecordFloatRows`;
// GENIUSLOCUSKIT_SPEC I-26):
//   1. Delete every `vectors` row of kind 1 and every `hnsw_graph` row, then
//      rebuild the resident binary index and the `.vec` sidecar from the
//      surviving rows so the sidecar's live count and generation match the
//      serving table. Kind 0 (binary fingerprints) and kind 2 (Arctic spans)
//      are never touched.
//   2. Release the CorpusKit consumer's representation claims on
//      vector_index 1 so the engine's reconcile, whose default-build lane
//      list is `[0]`, finds its claims equal to its desires and re-creates
//      nothing.
//   3. Stamp the estate format v1_7.
//
// The whole-record float lane is live, and an audition
// estate whose manifest names a whole-record provider (an `embedding_provider`
// value that is present, non-empty and not the span encoder) keeps its rows:
// the capsule stamps v1_7 without deleting anything, so the format still
// records that the vacuum decision was taken once. Every other estate is
// vacuumed under either build.
//
// Placement in the chain: LAST. The 1.5 → 1.6 capsule stamps v1_6 before this
// one runs, so a crash mid-chain never leaves an estate stamped v1_7 with an
// older capsule's work undone. `GLKMigrationCatalog.prepare` calls
// `runWholeRecordFloatVacuumMigration` after the 1.5 → 1.6 stamp and before
// `wireSubstores`, which is where the engine would otherwise reconcile its
// claims over the rows.
//
// Idempotent: a vacuumed estate deletes nothing, releases nothing and
// rewrites an identical sidecar; the stamp is a no-op at v1_7. A new
// estate is stamped current by provision or the catalog's
// `createCurrentLayout` without running the capsule, and is born without the
// rows.
//
// Enabled by the MigrationV1_6ToV1_7 trait and every MigrationFloor trait
// and the GLK_MIGRATION_V1_6_TO_V1_7 compile-time define.
//
import CorpusKit
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import SynapseKit
import os.log

/// What the capsule left behind.
public struct WholeRecordFloatVacuumMigrationReport: Sendable, Equatable {
    /// `vectors` rows of kind 1 deleted by this run.
    public let floatRows: Int
    /// `hnsw_graph` rows deleted by this run.
    public let graphRows: Int
    /// CorpusKit representation claims on vector_index 1 released by this run.
    public let claimsReleased: Int
    /// True when the rows were vacuumed (every default-build run); false
    /// when a whole-record provider named
    /// in the manifest and left an audition estate's rows in place.
    public let vacuumed: Bool
    /// The estate format the capsule stamped.
    public let format: EstateFormatVersion

    public init(
        floatRows: Int, graphRows: Int, claimsReleased: Int,
        vacuumed: Bool, format: EstateFormatVersion
    ) {
        self.floatRows = floatRows
        self.graphRows = graphRows
        self.claimsReleased = claimsReleased
        self.vacuumed = vacuumed
        self.format = format
    }
}
#endif
