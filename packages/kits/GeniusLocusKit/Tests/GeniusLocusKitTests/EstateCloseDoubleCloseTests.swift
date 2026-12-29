// EstateCloseDoubleCloseTests.swift
// T4: a second close() raises estateNotOpen. Design notes are in
// EstateCloseStorageTests.swift.

import Testing
import GeniusLocusKitTestSupport
import GeniusLocusKit

// MARK: - T4: double-close is safe

/// T4 — Calling close() twice on the same handle is safe: the second call raises
/// `.estateNotOpen`, not a crash or an unexpected error variant.
@Suite("close() — double-close safety", .scratchDirectory)
struct EstateCloseDoubleCloseTests {

    @Test
    func doubleCloseRaisesEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = EstateProvisionParams(
            estateName: "DoubleCloseTest",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "P",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: closeStorageTestOwner, params: params, now: fixedReferenceTime)

        // First close must succeed.
        try await kit.close(handle)

        // Second close on the same (now stale) handle must raise estateNotOpen.
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.close(handle)
        }
        if case .estateNotOpen(let uuid)? = thrown {
            #expect(uuid == handle.estateUUID,
                "estateNotOpen must carry the handle's UUID")
        } else {
            Issue.record("expected .estateNotOpen on double-close, got \(String(describing: thrown))")
        }
    }
}
