// ProvenanceTests+MutateProvenance.swift
// Tests for DrawerStore.mutateProvenance: the bit flip with its audit row, and the rollback on a missing drawer.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit
import SubstrateLib

extension ProvenanceTests {

    // MARK: - 4d. mutateProvenance happy path

    @Test("mutateProvenance flips bits and writes audit row atomically (cookbook §2.5)")
    func mutateHappyPath() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Capture: source_type=.user (raw 0) / confirmation=.unconfirmed (raw 0)
        // — both zero, so prior provenance = 0.
        let prior: Int64 = 0
        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111", provenance: prior), now: TestInstant.now)

        // New: source unchanged (.user/raw 0), confirmation flips to .userConfirmed
        // (raw 1 at bits 18–23 per cookbook §2.5) → newValue = 1 << 18 = 0x40000.
        let newValue: Int64 = (1 << 18)
        try await store.mutateProvenance(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newProvenance: newValue,
            changedBy: "bob",
            reason: "user reviewed",
            now: TestInstant.now
        )

        let loaded = try await store.getDrawer(id: "11111111-1111-4111-8111-111111111111")
        #expect(loaded?.provenance == newValue)
        #expect(loaded?.sourceType == .user)
        #expect(loaded?.confirmation == .userConfirmed)

        // Two audit events: genesis capture + this mutation; the mutation
        // event carries the new provenance snapshot.
        let events = try await store.auditEventsForRow(UUID(uuidString: "11111111-1111-4111-8111-111111111111")!)
        #expect(events.count == 2)
        #expect(events.last?.afterBitmaps.provenance == newValue)
        #expect(events.last?.actor == "bob")
    }

    // MARK: - 4e. Atomicity test

    @Test("mutateProvenance on missing drawer rolls back drawers and audit")
    func mutateAtomicityOnMiss() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Add one drawer with provenance=5 so we can verify it
        // remains untouched after a failed mutation against a
        // different (nonexistent) id.
        try await store.addDrawer(sampleDrawer(id: "eeeeeeee-1111-4111-8111-111111111111", provenance: 5), now: TestInstant.now)

        do {
            try await store.mutateProvenance(
                drawerId: "99999999-9999-4999-8999-999999999999",
                newProvenance: 99,
                changedBy: "bob",
                now: TestInstant.now
            )
            Issue.record("expected drawerNotFound for missing drawer")
        } catch let LocusKitError.drawerNotFound(id) {
            #expect(id == "99999999-9999-4999-8999-999999999999")
        }

        // Pre-existing drawer untouched.
        let stillThere = try await store.getDrawer(id: "eeeeeeee-1111-4111-8111-111111111111")
        #expect(stillThere?.provenance == 5)

        // The rejected mutation appended NO new event to the existing
        // drawer's trail (it only carries its genesis capture event).
        #expect(try await store.auditEventCountForRow(UUID(uuidString: "eeeeeeee-1111-4111-8111-111111111111")!) == 1)
    }
}
