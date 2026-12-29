import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: content-idempotent, tombstone-aware re-import and superseded predecessors.
// Over 150 lines: one suite extension keeping the idempotence and tombstone re-import tests together.

extension VaultBridgeTests {

    // MARK: - Content-idempotent and tombstone-aware import

    /// Re-importing the same vault (unchanged content) must not
    /// rotate the drawer UUID or supersede. The second import must leave the
    /// drawer UUID UNCHANGED and report `drawersSkippedUnchanged`.
    ///
    /// Non-resurrection: a note whose drawer was expunged must
    /// NOT be resurrected on re-import. The import must skip it and report
    /// `drawersSkippedTombstoned`.
    @Test("re-import with unchanged content skips supersession: UUID stable, count stable")
    func reimportUnchangedLeavesUUIDStable() async throws {
        let (kit, handle) = try await openEstate()
        let vault = try seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // First import: note lands as a new drawer.
        let first = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(first.drawersWritten == 1, "first import must write the drawer")
        #expect(first.drawersUpdated == 0)

        // Capture the drawer UUID before the second import.
        let drawersBefore = try await currentDrawers(kit, handle, now: now)
        let uuidBefore = try #require(drawersBefore.first?.id)

        // Second import: SAME vault, UNCHANGED content.
        // The idempotent guard must fire — UUID must not rotate, no supersession.
        let second = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(second.drawersWritten == 0, "second import of identical content must not write a new drawer")
        #expect(second.drawersUpdated == 0, "unchanged content must not trigger supersession")
        #expect(second.drawersSkippedUnchanged == 1, "unchanged content must be counted as skipped-unchanged")

        // Drawer count stable at 1.
        let drawersAfter = try await currentDrawers(kit, handle, now: now)
        #expect(drawersAfter.count == 1, "drawer count must remain stable at 1")

        // UUID must be identical — no UUID rotation took place.
        let uuidAfter = try #require(drawersAfter.first?.id)
        #expect(uuidAfter == uuidBefore, "drawer UUID must not rotate when content is unchanged (FINDING-1a)")
    }

    @Test("re-importing a note whose drawer was withdrawn does NOT resurrect it (FINDING-1b)")
    func reimportAfterWithdrawDoesNotResurrect() async throws {
        let (kit, handle) = try await openEstate()
        let vault = try seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // First import: note lands as a new drawer.
        let first = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(first.drawersWritten == 1, "first import must write the drawer")

        // Retrieve the drawer and withdraw it (moves to state=18, withdrawn).
        // Withdraw is the vault-operator mechanism for "this note must not resurface."
        // (Expunge/tombstone uses tombstonedAt != nil and is invisible to recall;
        // withdrawn drawers have tombstonedAt == nil and are detected by the
        // import guard via Filter.state(.withdrawn).)
        let drawers = try await currentDrawers(kit, handle, now: now)
        let drawer = try #require(drawers.first)
        try await kit.withdraw(handle, WithdrawFrame(rowID: drawer.id, reason: "test-withdrawal"), now: now)

        // Verify the estate is now empty of active (believed) drawers.
        let afterWithdraw = try await currentDrawers(kit, handle, now: now)
        #expect(afterWithdraw.isEmpty, "estate must have no active drawers after withdraw")

        // Re-import the SAME vault. The note's lineage is in the withdrawn set.
        // The import must NOT resurrect it — must skip and count as tombstoned.
        let second = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(second.drawersWritten == 0, "withdrawn note must NOT be resurrected on re-import (FINDING-1b)")
        #expect(second.drawersUpdated == 0)
        #expect(second.drawersSkippedTombstoned == 1, "withdrawn lineage must be counted as skipped-tombstoned")

        // Estate must remain empty — resurrection did not happen.
        let afterReimport = try await currentDrawers(kit, handle, now: now)
        #expect(afterReimport.isEmpty, "estate must remain empty after re-import of withdrawn lineage")
    }

    /// Cluster C: a note whose drawer was ERASED via `moot_erase_memory`
    /// (the `expunge` verb, which sets `tombstonedAt != nil`) must NOT be
    /// resurrected on re-import. Cluster B (`usedToBelieve`) cannot see expunged
    /// drawers, because recall pre-filters `tombstonedAt == nil`.
    /// `GeniusLocusKit.tombstonedLineageIDs(_:)` scans every drawer row, including
    /// tombstoned ones, and its erased set is unioned with the withdrawn set so both
    /// clusters are blocked.
    @Test("re-importing a note whose drawer was ERASED (expunged/tombstoned) does NOT resurrect it (FINDING-1b cluster C)")
    func reimportAfterExpungeDoesNotResurrect() async throws {
        let (kit, handle) = try await openEstate()
        let vault = try seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        // First import: note lands as a new drawer.
        let first = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(first.drawersWritten == 1, "first import must write the drawer")

        // Retrieve the drawer and EXPUNGE it (cluster C: tombstonedAt is set,
        // content blob zeroed). This mirrors `moot_erase_memory`.
        let drawers = try await currentDrawers(kit, handle, now: now)
        let drawer = try #require(drawers.first)
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id,
            reason: "test-expunge",
            confirmation: true
        ), now: now)

        // Verify the estate is now empty of active (believed) drawers.
        // NOTE: recall only sees non-tombstoned rows, so this is expected to be empty
        // regardless — the critical assertion is the re-import behaviour below.
        let afterExpunge = try await currentDrawers(kit, handle, now: now)
        #expect(afterExpunge.isEmpty, "estate must have no active drawers after expunge")

        // Re-import the SAME vault. The note's lineage is in the erased (cluster C)
        // set. The import must NOT resurrect it — must skip and count as tombstoned.
        let second = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(second.drawersWritten == 0,
                "erased note must NOT be resurrected on re-import — cluster C gap (moot_erase_memory)")
        #expect(second.drawersUpdated == 0)
        #expect(second.drawersSkippedTombstoned == 1,
                "erased lineage must be counted as skipped-tombstoned")

        // Estate must remain empty — resurrection did not happen.
        let afterReimport = try await currentDrawers(kit, handle, now: now)
        #expect(afterReimport.isEmpty,
                "estate must remain empty after re-import of erased (expunged) lineage")
    }

    // MARK: - Tombstone set excludes superseded predecessors

    /// A lineage superseded by a normal content update must NOT land in the
    /// tombstone set. Filtering cluster B with `Filter.usedToBelieve` (superseded,
    /// decayed, withdrawn, expired) would make the tombstone guard fire on any
    /// lineage that had ever been updated, blocking later imports and sensitivity
    /// raises.
    ///
    /// Scenario:
    ///   1. Import note v1   → drawer1 (lineage L, state=active)
    ///   2. Import note v2   → supersession: drawer1 (L, superseded), drawer2 (L, active)
    ///   3. Import note v3   → SHOULD be updated; MUST NOT be skipped as tombstoned
    ///   4. Import same v3 with sensitivity raise → MUST NOT be blocked by tombstone guard
    ///
    /// The tombstone recall uses `Filter.state(.withdrawn)` only, so ordinary
    /// superseded predecessors are invisible to the tombstone set.
    @Test("b70cce13: superseded predecessors do not block subsequent imports or sensitivity raises")
    func supersededLineageNotBlockedByTombstoneSet() async throws {
        let (kit, handle) = try await openEstate()
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }

        let mapping = DrawerMapping()
        let bridge = VaultBridge(kit: kit, mapping: mapping)
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        let notePath = vault.appendingPathComponent("Research/Note.md")

        // Step 1: import v1.
        try write("""
            ---
            room: research
            ---
            Version one of the note.
            """, to: notePath)
        let r1 = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(r1.drawersWritten == 1, "v1 must write a new drawer: \(r1)")
        #expect(r1.drawersSkippedTombstoned == 0, "no tombstones yet: \(r1)")

        // Step 2: import v2 (changed content) — supersession cascade fires.
        // drawer1 → superseded; drawer2 created as active.
        try write("""
            ---
            room: research
            ---
            Version two of the note — content has changed.
            """, to: notePath)
        let r2 = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(r2.drawersUpdated == 1, "v2 must supersede v1: \(r2)")
        #expect(r2.drawersSkippedTombstoned == 0, "update must not trigger tombstone: \(r2)")

        // Step 3: import v3 (changed content again). The superseded predecessor
        // must not block this update.
        try write("""
            ---
            room: research
            ---
            Version three of the note — second content update.
            """, to: notePath)
        let r3 = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(r3.drawersUpdated == 1,
                "v3 must update (not be skipped as tombstoned): \(r3)")
        #expect(r3.drawersSkippedTombstoned == 0,
                "superseded predecessor must NOT land in tombstone set: \(r3)")

        // Step 4: import v3 again with a sensitivity raise to .elevated.
        // .elevated is within the default sensitivityAtMost(.elevated) recall
        // ceiling, so it appears in believedDrawers without lifting the ceiling.
        try write("""
            ---
            room: research
            sensitivity: elevated
            ---
            Version three of the note — second content update.
            """, to: notePath)
        let r4 = try await bridge.importVault(at: vault, into: handle, now: now)
        // The sensitivity raise must land (the tier must go up) — not be skipped
        // as tombstoned. Unchanged content + sensitivity upgrade triggers
        // supersession (the isSensitivityUpgrade path in importNote).
        #expect(r4.drawersSkippedTombstoned == 0,
                "sensitivity raise must not be blocked by tombstone guard: \(r4)")
        #expect(r4.drawersUpdated == 1,
                "sensitivity raise with same content must trigger a supersession update: \(r4)")

        // Verify the estate now has exactly one active drawer at the raised tier.
        // .elevated is within the default recall ceiling so believedDrawers returns it.
        let active = try await believedDrawers(kit, handle, now: now)
        #expect(active.count == 1, "exactly one active drawer must remain: \(active.count)")
        let liveDrawer = try #require(active.first)
        #expect(liveDrawer.adjectiveSensitivity == .elevated,
                "sensitivity must have been raised to .elevated: \(liveDrawer.adjectiveSensitivity)")
    }
}
