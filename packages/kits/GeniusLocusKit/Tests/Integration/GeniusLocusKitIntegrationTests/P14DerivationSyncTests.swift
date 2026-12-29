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

// P14DerivationSyncTests: the suite, a source contested during inference, and the fixture's engines
// carrying no background drain. The other cases are in P14DerivationSyncTests+<Behaviour>.swift beside it;
// the two-estate pair (Pair, pair()) is in P14DerivationSyncTestsSupport.swift, the other helpers in
// P14DerivationSyncTestsSupport+<Part>.swift.

@Suite("P14 product artifact transport and receiver acceptance", .serialized)
struct P14DerivationSyncTests {
    let now = Date(timeIntervalSince1970: 1_800_000_000)

    @Test("a source contested during inference transfers: the staged artifact carries the guarded row's bitmaps and the receiver accepts it",
          arguments: [false, true])
    func contestDuringInferenceTransfers(storedLowercase: Bool) async throws {
        let p = try await pair(contestDuringInference: true)
        let estate = try await p.a.estate(for: p.ah)
        #expect(try await estate.getDrawers(ids: [p.source.id]).first?.state == .contested)
        let staged = try JSONDecoder().decode(TypedFactArtifact.self,
            from: try await canonicalPayload(p.sa, resultID: p.result.resultID)).facts
        let stored = Dictionary(uniqueKeysWithValues: try await estate.allKGFacts()
            .filter { $0.sourceDrawerID == p.source.id }.map { ($0.id, $0) })
        #expect(!staged.isEmpty && staged.count == stored.count)
        for fact in staged {
            let row = try #require(stored[fact.id])
            #expect(fact.adjectiveBitmap == row.adjectiveBitmap && fact.provenanceBitmap == row.provenanceBitmap,
                "the artifact and the stored row agree bit for bit, state field included")
            #expect(fact.state == .contested)
        }
        try await sendAll(p)
        if storedLowercase { try await storeSourceLowercase(p) }
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted, "the receiver's fact-row comparison accepts the transferred artifact")
        #expect(try await visible(p).count == stored.count)
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    /// Each CloudKitSyncEngine that enable() starts holds an OutboxDrainDebouncer
    /// that runs a push on its own once outbox writes go quiet. That background
    /// drain races the explicit transport this suite drives (send() and the
    /// direct push()/pull() calls), so a push or pull the test did not ask for
    /// changes the counts the assertions check, and makes
    /// `emptyReplacementAndManualCompatibility` flaky under load. The
    /// assertions here require the debouncer to be absent on the fixture's
    /// engines, both at setup and after a restart, so the explicit calls are
    /// the only transport.
    @Test("the fixture's engines carry no background drain, so the test's explicit push and pull are the only transport")
    func fixtureEnginesCarryNoBackgroundDrain() async throws {
        let p = try await pair()
        #expect(await p.transport.engineA.stateActor.drainDebouncer == nil, "engine A holds a background drain")
        #expect(await p.transport.engineB.stateActor.drainDebouncer == nil, "engine B holds a background drain")
        let restarted = try await p.transport.restartEngine(p.transport.engineB, storage: p.sb)
        // restartEngine returns an engine that enable() has just given a drain, so it
        // is detached here before the check, the same as at the restart sites in
        // P14DerivationSyncTests+EmptyReplacement.swift and P14DerivationSyncTestsSupport+Flows.swift.
        await detachBackgroundDrain(restarted)
        #expect(await restarted.stateActor.drainDebouncer == nil, "the restarted engine B holds a background drain")
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}
