#if GLK_MIGRATION_V1_4_TO_V1_5
// GLK estate-format 1.4 → 1.5 migration capsule.
//
// Every populated estate stores the vector tier's two old kit ids
// (`VectorKit`, `VectorKitClaims`) as one row each in PersistenceKit's
// schema-version ledger. A store that finds no ledger row under its declared
// id treats the estate as version 0 and replays its ladder from the start
// against the v6 layout. That replay rebuilds `vectors` through a copy table
// that folds every row's generation to 0, and it fails outright when a serving
// and a shadow row share a key. The ledger also keeps a duplicate row under the
// old id. This capsule moves both rows to their new ids through
// `Storage.renameSchemaKit(from:to:)` (PERSISTENCEKIT_SPEC I-7a), keeping
// version and applied-at, then stamps the estate format v1_5
// (GENIUSLOCUSKIT_SPEC I-24).
//
// Placement in the chain: the rewrite runs BEFORE every older capsule (the
// 1.0→1.1 capsule opens the vector store) and the v1_5 stamp is written LAST,
// after the 1.3→1.4 capsule has stamped v1_4, so a crash mid-chain never
// leaves an estate stamped v1_5 with an older capsule's work undone.
// `GLKMigrationCatalog.prepare` calls `rewriteStorageLedgerKitIDs` at the top
// of the chain and `runStorageLedgerKitIDMigration` at the end. Both run
// before `wireSubstores`, which is where the renamed store opens.
//
// The (old, new) pairs come from the kit that owns the ids: SynapseKit's
// `formerKitIDs` (oldest first) and `kitID` on `VectorStore` and
// `VectorRepresentationClaims`, so the capsule, the stores' own
// `prepareSchemaLedger(storage:)` open-time rename, and the ledger id a
// migrated estate carries all read one source. This capsule covers the first
// rename of the tier (`formerKitIDs[0]`); a later rename appends to
// `formerKitIDs` and needs its own capsule.
//
// Enabled by the MigrationV1_4ToV1_5 trait and every MigrationFloor trait
// (floors 1.1 through 1.4 compile this capsule alone) and the
// GLK_MIGRATION_V1_4_TO_V1_5 compile-time define.
//
// Migration steps (all idempotent):
//   1. Rewrite each ledger pair in `GeniusLocusKit.storageLedgerKitIDRenames`;
//      a pair with no old row is a no-op, a pair with rows under both ids is
//      reported and left as it is.
//   2. Stamp the estate format v1_5.
//
// Logging: Apple OSLog, subsystem "com.mootx01.kit", category "GeniusLocusKit".

import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import SynapseKit
import os.log

/// Errors thrown by the storage-ledger kit-id migration capsule.
public enum StorageLedgerKitIDMigrationError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    /// The estate's storage backend could not be accessed.
    case storageUnavailable(reason: String)
    /// The ledger row for `kitID` could not be read or moved.
    case renameFailed(kitID: String, reason: String)
    /// The estate-format stamp could not be written.
    case stampFailed(reason: String)

    public var description: String {
        switch self {
        case let .storageUnavailable(reason):
            return "storage-ledger kit-id migration: storage unavailable — \(reason)"
        case let .renameFailed(kitID, reason):
            return "storage-ledger kit-id migration: ledger rename of \(kitID) failed — \(reason)"
        case let .stampFailed(reason):
            return "storage-ledger kit-id migration: estate-format stamp failed — \(reason)"
        }
    }
}
#endif
