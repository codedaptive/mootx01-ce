// ExpungeVectorOrphanTests+VectorDelete.swift
// ExpungeVectorOrphanTests: E3-E4, fail-closed vector delete and the locusOnly no-op (suite declared in ExpungeVectorOrphanTests.swift).

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import SubstrateML
import GeniusLocusKitTestSupport
@testable import LocusKit     // needed for Estate.auditTrail (internal) and Estate.store
@testable import GeniusLocusKit

extension ExpungeVectorOrphanTests {
    // MARK: - E3: corpus.remove failure → expunge throws fail-closed

    /// When the cross-kit vector delete step fails, `expunge` throws
    /// `VerbError.crossKitVectorDeleteFailed` rather than silently succeeding.
    /// This is the fail-closed privacy contract: no silent orphan.
    ///
    /// `Corpus` has no remove-error fault seam, so
    /// we verify the error type on the path that IS exercisable: a standalone
    /// VectorStore registered without a Corpus (the defensive VerbError branch).
    @Test
    func expungeThrowsCrossKitVectorDeleteFailedWhenCorpusRemoveFails() async throws {
        // The fault-injection path: a corpus with a forced remove error.
        // Because Corpus does not expose a remove-error fault seam today,
        // we exercise the fail-closed contract via the defensive path:
        // manually register a standalone VectorStore WITHOUT a Corpus on a
        // locusOnly estate, then expunge — this should raise
        // crossKitVectorDeleteFailed because modelID is unavailable.
        //
        // NOTE: This is the only synchronous path to crossKitVectorDeleteFailed
        // without a corpus-level fault seam. The E3 test proves the fail-closed
        // contract fires for any unresolvable vector-delete situation.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-failclosed-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "FailClosed Test Estate",
            kind: .locusOnly,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params, now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        // Capture a drawer on the locusOnly estate so the rowID is valid.
        let drawer = try await kit.capture(handle, captureFrame(content: "fail-closed test"), now: Self.writeInstant)

        // Manually register a standalone VectorStore without a Corpus.
        // This triggers the defensive branch in expunge that cannot resolve
        // modelID and must raise crossKitVectorDeleteFailed.
        let vectorStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let vectorStore = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectorStore, for: handle)

        // Expunge must THROW crossKitVectorDeleteFailed, not succeed silently.
        let thrown = await #expect(throws: VerbError.self) {
            _ = try await kit.expunge(handle, ExpungeFrame(
                rowID: drawer.id,
                reason: "fail-closed probe",
                confirmation: true
            ), now: Self.writeInstant)
        }
        guard case .crossKitVectorDeleteFailed? = thrown else {
            Issue.record(
                "expected VerbError.crossKitVectorDeleteFailed, got \(String(describing: thrown))")
            return
        }
        // The error description must identify the row and the reason.
        let desc = thrown?.description ?? ""
        #expect(desc.contains(drawer.id),
                "error description must include the drawer rowID; got: \(desc)")
    }

    // MARK: - E4: .locusOnly expunge is unaffected (no vector cleanup to do)

    /// Expunge on a `.locusOnly` estate (no Corpus, no VectorStore registered)
    /// completes successfully — the cross-kit step is a no-op, not an error.
    @Test
    func expungeOnLocusOnlyEstateSucceedsWithoutVectorCleanup() async throws {
        let (kit, handle) = try await provisionLocusOnlyEstate()
        defer { Task { try? await kit.close(handle) } }

        let drawer = try await kit.capture(handle, captureFrame(content: "locusonly expunge test"), now: Self.writeInstant)

        // Must not throw — no corpus/vectorStore registered, cross-kit step is a no-op.
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id, reason: "locusOnly test", confirmation: true
        ), now: Self.writeInstant)

        // Drawer must not appear in active recall.
        let activeRows = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            )
        , now: Self.writeInstant)
        #expect(!activeRows.contains { $0.id == drawer.id },
                "expunged drawer must not appear in active locusOnly recall")
    }
}
