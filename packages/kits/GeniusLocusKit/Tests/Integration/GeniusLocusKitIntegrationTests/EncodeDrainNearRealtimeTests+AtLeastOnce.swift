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

// EncodeDrainNearRealtimeTests: a transient ingest failure is retried and every capture still lands.

extension EncodeDrainNearRealtimeTests {
    // MARK: - AT-LEAST-ONCE (transient ingest failure is retried, never lost)

    /// A burst where an injected TRANSIENT ingest failure hits mid-stream: the
    /// failed ingests are RETRIED (Corpus ingest is idempotent) and EVENTUALLY
    /// LAND, so every capture is recallable. Nothing is silently dropped on a
    /// transient failure — at-least-once delivery from the drain hand-off. The
    /// burst is eight captures, as in the burst test (EncodeDrainNearRealtimeTests+Burst.swift);
    /// no drain bound (the claim size, the three ingest attempts) is near eight.
    @Test
    func burstWithInjectedTransientIngestFailureStillReaches100Percent() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let n = 8
        func uniqueToken(_ i: Int) -> String {
            let padded = String(format: "%03d", i)
            let letters = padded.map { ch -> Character in
                Character(UnicodeScalar(UInt8(97 + (Int(String(ch)) ?? 0))))
            }
            return "qzx" + String(letters) + "xq"
        }

        // Inject a TRANSIENT per-drawer ingest failure: each drawer's FIRST
        // ingest attempt fails once, then its retry succeeds (a true transient
        // fault that clears, not a permanent one). The bounded at-least-once
        // retry in the Corpus drain (`contentIngestMaxAttempts`) must re-attempt and
        // land every job. Tracking per-drawer (not a global budget) is what makes
        // the fault transient — a global "fail the next N attempts" budget would
        // let early jobs exhaust their whole retry budget on themselves and be
        // (correctly) dropped as permanent failures, a different scenario.
        //
        // The encode pipeline lives in CorpusKit now, so the failure hook is
        // armed on the estate's Corpus (reached via the GLK actor's corpusKits
        // registry). A failed job is retried in place, in the same drain pass,
        // up to `contentIngestMaxAttempts` (CorpusContentEngine.drainIndexBatch).
        let failedOnce = FirstAttemptFailureSet()
        let corpus = await kit.corpusKits[handle]
        #expect(corpus != nil, "a provisioned GLK estate must hold a Corpus to arm the ingest seam")
        await corpus?._armIngestFailureHook { sourceID in
            if failedOnce.shouldFailFirstAttempt(sourceID) {
                throw InjectedTransientIngestError()  // transient: fails once per drawer, then clears
            }
        }

        var idByIndex: [Int: String] = [:]
        for i in 0..<n {
            let d = try await kit.capture(handle, captureFrame(uniqueToken(i)), mode: .regular, now: Self.writeInstant)
            idByIndex[i] = d.id
        }
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(300))
        // The retry path was taken: every drawer's first attempt failed.
        #expect(failedOnce.injectedCount == n,
            "every drawer's first ingest attempt must have failed (got \(failedOnce.injectedCount)/\(n))")

        var recalled = 0
        for i in 0..<n {
            let result = try await kit.recall(handle, corpusOnlyRequest(query: uniqueToken(i)), now: Self.writeInstant)
            if result.hits.contains(where: {
                $0.drawer?.id == idByIndex[i] && $0.sources.contains(.corpusBM25)
            }) {
                recalled += 1
            }
        }
        // Despite EVERY drawer's first ingest attempt failing transiently,
        // at-least-once retry lands every job — 100% recallable, nothing lost.
        #expect(recalled == n,
            "at-least-once retry must land ALL jobs despite injected transient failures (got \(recalled)/\(n))")
    }
}
