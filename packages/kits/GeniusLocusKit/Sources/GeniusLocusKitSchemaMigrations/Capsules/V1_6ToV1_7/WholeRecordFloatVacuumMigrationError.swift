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

/// Errors thrown by the whole-record float vacuum migration capsule.
public enum WholeRecordFloatVacuumMigrationError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    /// The estate's storage backend could not be accessed.
    case storageUnavailable(reason: String)
    /// The float or graph rows could not be deleted or the sidecar rebuilt.
    case vacuumFailed(reason: String)
    /// The representation claim on vector_index 1 could not be released.
    case claimReleaseFailed(reason: String)
    /// The estate-format stamp could not be written.
    case stampFailed(reason: String)

    public var description: String {
        switch self {
        case let .storageUnavailable(reason):
            return "whole-record float vacuum migration: storage unavailable — \(reason)"
        case let .vacuumFailed(reason):
            return "whole-record float vacuum migration: vacuum failed — \(reason)"
        case let .claimReleaseFailed(reason):
            return "whole-record float vacuum migration: claim release failed — \(reason)"
        case let .stampFailed(reason):
            return "whole-record float vacuum migration: estate-format stamp failed — \(reason)"
        }
    }
}
#endif
