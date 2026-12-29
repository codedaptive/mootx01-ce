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

// EncodeDrainNearRealtimeTests: every capture of a burst becomes recallable after queue settlement.

extension EncodeDrainNearRealtimeTests {
    // MARK: - LOAD (burst)

    /// Every regular capture of a burst becomes recallable after queue
    /// settlement; none is dropped. Eight captures arrive while the worker
    /// drains, and no claim, batch or retry bound on this path is near eight
    /// (the claim bound is 2,048), so a larger burst takes the same path.
    @Test
    func burstCapturesAllBecomeRecallableNoneDropped() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let n = 8
        // Each doc carries a UNIQUE distinctive token so BM25 can isolate it
        // (a token shared by ALL docs has IDF 0 in BM25 and scores nothing — so
        // a "find them all by one shared marker" query is degenerate by design).
        // The token is a PURE-ALPHA single word: a fixed prefix, the index
        // spelled in letters at FIXED WIDTH (3-digit zero-padded, each digit
        // 0→"a"…9→"j"), and a consonant suffix "xq". Fixed width means no token
        // is a prefix of another (so distinct indices never share a BM25
        // term/stem); the consonant suffix keeps Porter2 from trimming; the
        // all-alpha shape keeps the tokenizer from splitting. Each index thus
        // yields a distinct, collision-free, high-IDF token. e.g. index 12 →
        // "qzxaacxq" (012 → a,a,c).
        func uniqueToken(_ i: Int) -> String {
            let padded = String(format: "%03d", i)
            let letters = padded.map { ch -> Character in
                Character(UnicodeScalar(UInt8(97 + (Int(String(ch)) ?? 0))))
            }
            return "qzx" + String(letters) + "xq"
        }
        var idByIndex: [Int: String] = [:]

        // Accept every capture before awaiting settlement of the burst.
        // Content is the unique token ONLY (no shared filler words): a shared
        // word would match every doc via BM25 and bury the target below the
        // recall limit, masking a successful ingest as a miss. With only the
        // distinctive token, a query for it matches exactly one doc.
        for i in 0..<n {
            let d = try await kit.capture(
                handle, captureFrame(uniqueToken(i)),
                mode: .regular, now: Self.writeInstant)
            idByIndex[i] = d.id
        }
        // Drain barrier: the QUEUE must fully drain without wedging. This is the
        // pipeline subject — QueueKit absorbing the burst and the drain worker
        // clearing it while captures still arrive. awaitEncodeDrain ACTIVELY
        // confirms both queue frontiers (pending + in-flight) reach zero,
        // throwing drainTimeout if the queue wedges — so reaching past it
        // proves the burst did NOT wedge and every one of the burst's jobs
        // reached a terminal state (none stranded in the queue). This is the burst proof for the queue layer (the
        // "queue did not wedge, nothing dropped").
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(300))

        // End-to-end recall over the REGULAR + DRAIN path: EVERY one of the
        // burst captures is BM25-recallable by its distinctive token, proving the
        // drained jobs were all ingested. This asserts 100% — not a tolerance.
        var recalled = 0
        for i in 0..<n {
            let targetID = idByIndex[i]
            let result = try await kit.recall(handle, corpusOnlyRequest(query: uniqueToken(i)), now: Self.writeInstant)
            if result.hits.contains(where: {
                $0.drawer?.id == targetID && $0.sources.contains(.corpusBM25)
            }) {
                recalled += 1
            }
        }
        // Every regular-mode burst capture must become recallable.
        #expect(recalled == n,
            "ALL of the burst must be BM25-recallable end-to-end (got \(recalled)/\(n))")
    }
}
