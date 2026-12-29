#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: fault-injected resume reaches the uninterrupted outcome, including
// from a missing or reordered rebuild cursor.

extension SharedContentMigrationTests {
    // MARK: - Fault-injected resume equivalence

    /// Slow by design (about 6 s): it builds eight legacy estates (one
    /// reference plus one per fault state) and runs the full migration with
    /// the default five-signal ensemble on each, twice for every faulted one.
    /// The cost is the per-state coverage, not the data: each estate holds
    /// two drawers.
    @Test func faultAfterEveryStateResumesToTheSameOutcome() async throws {
        let contents = ["Resume drawer one.", "Resume drawer two."]

        // Uninterrupted reference run.
        let (kitRef, handleRef, storageRef, _, urlRef) =
            try await makeLegacyEstate(drawerContents: contents)
        defer { try? FileManager.default.removeItem(at: urlRef) }
        let reference = try await kitRef.runSharedContentMigration(handle: handleRef, admission: mintSchemaUpgradeAdmission(), now: now)
        let referenceInventory = try await DatabaseInventory.capture(
            storage: storageRef, tables: ["vectors", "corpus_index_state"],
            excludingColumns: ["vectors": ["id"]])

        let faultStates: [SharedContentMigrationState] = [
            .discovered, .canonicalValidated, .legacyInventoryCaptured,
            .legacyDerivedCleared, .legacySchemaRetired, .drawerIndexRebuilt,
            .verified
        ]
        for fault in faultStates {
            let (kit, handle, storage, _, url) =
                try await makeLegacyEstate(drawerContents: contents)
            defer { try? FileManager.default.removeItem(at: url) }

            await kit._setSharedContentFault(fault)
            await #expect(throws: SharedContentMigrationError.self) {
                try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            }
            // Resume: the rerun continues from the persisted state and
            // reaches the SAME outcome as the uninterrupted run.
            let resumed = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            #expect(resumed.state == reference.state,
                    "fault after \(fault.rawValue) must resume to the reference state")
            #expect(resumed.legacyChunkCount == reference.legacyChunkCount)
            #expect(resumed.rebuiltContentCount == reference.rebuiltContentCount)
            let inventory = try await DatabaseInventory.capture(
                storage: storage, tables: ["vectors", "corpus_index_state"],
                excludingColumns: ["vectors": ["id"]])
            // Logical derived bytes match the uninterrupted run (surrogate
            // vector ids and drawer UUIDs differ per estate, so compare
            // counts, not folds, across DIFFERENT estates; folds prove
            // intra-estate stability elsewhere).
            #expect(inventory.map(\.rowCount) == referenceInventory.map(\.rowCount),
                    "fault after \(fault.rawValue): row populations must match the uninterrupted run")
        }
    }

    /// A rebuild interrupted mid-step leaves `legacySchemaRetired` with a
    /// checkpoint cursor. Two cursors the resume must survive, each written
    /// into the record before resuming (nothing is indexed yet):
    /// - an id that is no longer in the active list (its Drawer was retired
    ///   or emptied between the interruption and the resume);
    /// - an id that is in the list, as a cursor written while the list had
    ///   another order would be: it marks the ids before it as done though
    ///   they were never indexed.
    /// Both must reach the uninterrupted outcome with every Drawer indexed.
    /// Rust twin: `resume_with_a_missing_or_reordered_cursor_covers_every_drawer`.
    @Test func resumeWithAMissingOrReorderedCursorCoversEveryDrawer() async throws {
        let contents = ["Cursor drawer one.", "Cursor drawer two.", "Cursor drawer three."]
        for cursorCase in ["missing", "reordered"] {
            let (kit, handle, storage, drawerIDs, url) =
                try await makeLegacyEstate(drawerContents: contents)
            defer { try? FileManager.default.removeItem(at: url) }
            await kit._setSharedContentFault(.legacySchemaRetired)
            await #expect(throws: SharedContentMigrationError.self) {
                try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            }
            await kit._setSharedContentFault(nil)

            let store = SharedContentMigrationStore(storage: storage)
            var record = try #require(try await store.load())
            #expect(record.state == .legacySchemaRetired)
            record.rebuildCursor = cursorCase == "missing"
                ? "DD000000-0000-4000-8000-000000000009" : drawerIDs[1]
            try await store.save(record, now: now)

            let resumed = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
            #expect(resumed.state == .reclaimPending, "\(cursorCase) cursor")
            #expect(resumed.rebuiltContentCount == contents.count, "\(cursorCase) cursor")
        }
    }
}

#endif
