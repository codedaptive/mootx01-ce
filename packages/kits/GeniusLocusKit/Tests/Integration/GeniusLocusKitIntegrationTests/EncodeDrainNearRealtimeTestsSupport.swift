import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// EncodeDrainNearRealtimeTests support: the write instant, the background-settle wait, the estate, capture frame
// and recall requests the tests use, and the transient-fault injector of the at-least-once case.

extension EncodeDrainNearRealtimeTests {
    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    /// Waits until the background encode worker settles the queue, observing it
    /// through the read-only `drainStatuses` (it never claims or drains, so the
    /// worker alone delivers). The event is `DrainStatus.encodeSettled`. The
    /// stall backstop restarts whenever the encode lane's counts or detail
    /// change, so a slow but progressing worker under a saturated parallel run
    /// is waited out; only a worker that makes no progress for `stall` fails,
    /// and the failure names the last counts it saw.
    func awaitBackgroundEncodeSettled(
        _ kit: GeniusLocusKit,
        _ handle: EstateHandle,
        stall: Duration = .seconds(300)
    ) async throws {
        var last: DrainStatus?
        var stalledSince = ContinuousClock.now
        while true {
            let statuses = try await kit.drainStatuses(handle, now: Date())
            if DrainStatus.encodeSettled(statuses) { return }
            let encode = statuses.first { $0.name == DrainStatus.corpusEncodeName }
            if encode != last {
                last = encode
                stalledSince = ContinuousClock.now
            } else if stalledSince.duration(to: ContinuousClock.now) > stall {
                Issue.record("the background encode worker made no progress for \(stall): \(String(describing: encode))")
                return
            }
            try await Task.sleep(for: .milliseconds(5))
        }
    }

    func provisionGLKEstate(kit: GeniusLocusKit = GeniusLocusKit()) async throws -> (GeniusLocusKit, EstateHandle) {
        let owner = OwnerCredentials(ownerIdentifier: "owner-near-realtime-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Near-Realtime Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none
        )
        // INTENTIONAL single-provider: this suite exercises the
        // encode-drain near-realtime path, not recall content, so it pins the
        // Corpus to the lightweight deterministic signal (no training cost). The
        // five-signal default's recall payoff is proven in the dedicated
        // ProvisionDefaultEnsembleTests / DefaultEnsembleRecallPayoffTests.
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: Self.writeInstant)
        return (kit, handle)
    }

    func captureFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "near-realtime-tests",
            latticeAnchor: .udc("000"),
            addedBy: "near-realtime-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    func hybridRequest(query: String, limit: Int = 200) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc),
            mode: .hybrid,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }

    /// A CorpusKit-BM25-only request: isolates the semantic lane the encode
    /// worker lights, so a distinctive-token query returns exactly its doc
    /// without the hybrid vector lane crowding the candidate frontier.
    func corpusOnlyRequest(query: String, limit: Int = 200) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: query,
            origin: .internal
        )
    }
}

/// A throwaway error used only to simulate a transient ingest fault in the
/// at-least-once force-test.
struct InjectedTransientIngestError: Error {}

/// Tracks which drawers have already had their (single) transient ingest failure
/// injected. The encode-drain ingest hook runs on the Corpus actor (serialised),
/// but the closure is `@Sendable`, so the set is lock-guarded for Sendable
/// safety. The FIRST ingest attempt for a given drawer fails once; every
/// subsequent attempt for that drawer succeeds — a transient fault that clears.
final class FirstAttemptFailureSet: @unchecked Sendable {
    private let lock = NSLock()
    private var alreadyFailed: Set<String> = []
    /// Returns true exactly once per drawer id (its first attempt), false after.
    func shouldFailFirstAttempt(_ drawerID: String) -> Bool {
        lock.lock(); defer { lock.unlock() }
        return alreadyFailed.insert(drawerID).inserted
    }
    /// The number of failures injected so far: one per drawer that has failed.
    var injectedCount: Int {
        lock.lock(); defer { lock.unlock() }
        return alreadyFailed.count
    }
}
