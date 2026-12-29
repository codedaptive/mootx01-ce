#if GLK_MIGRATION_V1_17_TO_V1_18
import Foundation
import CorpusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.17→1.18, the tombstone shared-rows hop: marks every CorpusKit
/// tombstone that does not yet carry bit 16 (`sharedRowsRetained`), then stamps
/// 1.18 last, so an interrupted run retries the same idempotent pass.
///
/// Why: a removal now records bit 16 when it left vector rows in a
/// representation family another consumer claims, and CorpusKit's release sweep
/// (`releaseRetainedSharedRows`, run by `reconcileConfiguredProviders` on every
/// open) deletes those rows once the last foreign claim is gone. A tombstone
/// written before CorpusKit recorded the bit cannot say whether its removal
/// kept rows, so this hop marks every such tombstone as one that may have. The
/// sweep then deletes whatever rows the tombstone's exact keys still name in
/// each family no longer shared, and clears the bit once no shared family
/// remains; a tombstone whose rows were all deleted at removal costs one
/// exact-key delete that matches nothing. Until the sweep runs, recall in both
/// kits drops tombstoned content ids, so a kept row is never served.
///
/// The bit is CorpusKit's: the hop sets it through
/// `CorpusIndexStateStore.softRemove(contentID:now:sharedRowsRetained:)`, the
/// call CorpusKit's own remove path makes, which leaves the row a tombstone
/// with bit 16 and its applied cursor kept. Rows that are not tombstones, and
/// tombstones that already carry the bit, are not written.
public enum TombstoneSharedRowsMigration {
    public enum Error: Swift.Error, Sendable, Equatable {
        case unsupportedFormat(EstateFormatVersion?)
    }

    /// What one run did.
    public struct Report: Sendable, Equatable {
        /// Tombstones that gained bit 16.
        public let marked: Int
    }

    @discardableResult
    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> Report {
        _ = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_18 { return Report(marked: 0) }
        guard found == .v1_17 else { throw Error.unsupportedFormat(found) }
        try await migrateUnrecordedSchema(
            of: storage, to: CorpusIndexStateStore.schemaDeclaration, heldAt: 4, admission: admission)
        let indexState = CorpusIndexStateStore(storage: storage)
        var marked = 0
        for state in try await indexState.allStates()
        where state.isRemoved && !state.isSharedRowsRetained {
            try await indexState.softRemove(
                contentID: state.contentID, now: now, sharedRowsRetained: true)
            marked += 1
        }
        try await format.stamp(.v1_18, now: now)
        return Report(marked: marked)
    }
}
#endif
