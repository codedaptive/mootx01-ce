import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: a duplicate delivery and a transport restart keep the accepted projection, and a
// stronger complete-empty result replaces protocol facts (its flow is in P14DerivationSyncTestsSupport+Flows.swift).

extension P14DerivationSyncTests {
    @Test("duplicate and transport restart preserve the accepted projection without echo")
    func duplicateAndRestart() async throws {
        let p = try await pair(); try await sendAll(p)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .accepted)
        let expected = Set(try await visible(p).map(\.id)); #expect(expected.count == 1)
        let oldEngine = await p.transport.engineB
        let restarted = try await p.transport.restartEngine(oldEngine, storage: p.sb)
        await detachBackgroundDrain(restarted)
        _ = try await restarted.pull()
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .retained)
        #expect(Set(try await visible(p).map(\.id)) == expected)
        // On failure, names the outbox entries B holds before the push.
        let residue = try await OutboxStore.readBatch(from: p.sb, limit: Int.max)
            .map { "\($0.tableName)/\($0.event.rawValue)/\($0.rowKey.prefix(8))" }
        #expect(try await restarted.push().pushed == 0, "B's outbox held [\(residue.joined(separator: ", "))]")
        #expect(try await rows(p.sb, "derivation_acceptance").count == 1)
        #expect(await p.extractor.calls == 1)
    }

    @Test("stronger complete-empty replaces protocol facts, preserves manual facts, and weaker late results cannot undo it")
    func emptyReplacementAndManualCompatibility() async throws {
        try await emptyReplacementFlow(delayedObserver: false)
    }

    @Test("stronger complete-empty replaces protocol facts, preserves manual facts, and weaker late results cannot undo it when the producer's observer is slow")
    func emptyReplacementHoldsWhenTheProducersObserverIsSlow() async throws {
        try await emptyReplacementFlow(delayedObserver: true)
    }
}
