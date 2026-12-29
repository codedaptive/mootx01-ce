// EstateDestroyCanonicalContentTests.swift
// R-217 T1: destroy keeps canonical drawer content on a SQLite estate. The suite comment
// below has the design notes; EstateProvisionLifecycleTests.swift indexes T1–T13 and the shared helpers.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - R-217 T1: destroy keeps canonical content (contract vector T1)

/// R-217: `destroy()` tears down derived state only (the Corpus recall index and
/// the vectors) and then closes the estate. It rewrites no canonical row, so a
/// drawer filed before destroy reads back unchanged from the same backing file.
@Suite("EstateDestroy — R-217 destroy keeps canonical content", .scratchDirectory)
struct EstateDestroyCanonicalContentTests {

    @Test
    func destroyLeavesCanonicalDrawerContentIntact() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("destroy-canonical-\(UUID().uuidString).sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: configuration)
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: provisionTestOwner,
            params: EstateProvisionParams(
                estateName: "Destroy Canonical Content Estate",
                kind: .glk,
                zoomWindowLow: 1,
                zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork",
                syncMode: .none,
                // Ephemeral: the identity key stays in memory, so this test writes no Keychain item.
                lifetime: .ephemeral
            ), now: fixedReferenceTime
        )

        let content = "R-217 canonical content survives destroy"
        let filed = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed,
            room: "destroy-canonical",
            latticeAnchor: .udc("000"),
            addedBy: "destroy-canonical",
            embeddingModelID: "test-model-v1"
        ), now: EstateProvisionGLKTests.captureNow)
        let estate = try await kit.estate(for: handle)
        let drawersBefore = try await estate.allDrawers()
        let countBefore = drawersBefore.count
        let contentBefore = drawersBefore.first { $0.id == filed.id }?.content
        #expect(contentBefore == content, "premise: the filed drawer must carry the stored string before destroy")

        try await kit.destroy(storage: storage, handle: handle)

        // Read back from the same backing file through a fresh storage on it.
        let reopened = try SQLiteStorage(configuration: configuration)
        let reopenedEstate = try await LocusKit.Estate.open(
            storage: reopened, owner: provisionTestOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let drawersAfter = try await reopenedEstate.allDrawers()
        await reopened.close()

        let contentAfter = drawersAfter.first { $0.id == filed.id }?.content
        #expect(contentAfter == content,
            "destroy must leave the canonical drawer content exactly as stored; got \(String(describing: contentAfter))")
        #expect(drawersAfter.count == countBefore,
            "destroy must leave the drawer count unchanged; before=\(countBefore), after=\(drawersAfter.count)")
    }
}
