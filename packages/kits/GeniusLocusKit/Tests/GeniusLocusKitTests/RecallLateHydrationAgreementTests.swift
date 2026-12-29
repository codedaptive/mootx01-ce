// RecallLateHydrationAgreementTests.swift
//
// The recall outcomes both ports share under GENIUSLOCUSKIT_SPEC, in three
// fixture cases: the body-free pool with late body reads, the content
// tie-break on bodies, and the pool of every lane's proposals before the
// caps. Each test asserts the outcome the spec gives, which the Rust golden
// (`rust/tests/golden/recall_outputs.json`) and the Rust twin
// `rust/tests/recall_late_hydration_agreement.rs` record for the same case:
// the hits as fixture labels in order (`d<i>` = the i-th captured drawer) and
// whether each carries a body. Every fixture is built with LocusKit's
// debug-only sequential drawer ids (`DrawerIDMint.withSequentialDrawerIDs`),
// as the Rust golden's are, so a tie that falls to the id orders the same way
// in both ports.
//
//   (a) graph_lane/two_wings | UnionBest MatrixAware structured question:
//       both rows return their bodies (the returned-rows body read).
//   (b) span_rerank_stage/ledger | CorpusOnly and Hybrid Raw question, at
//       `.structured` and `.bitmapOnly`: a BM25 score tie is ordered by the
//       rows' bodies, read at `.full` for the tie-break whatever the request's
//       level; the returned rows carry no body.
//   (d)–(h) the shared failure, depth and filter rules: a failed pool load
//       keeps its rows without a drawer; Hybrid's index is the whole locus
//       scan; a failed CorpusOnly load keeps its candidates; the Hybrid and
//       CorpusOnly Hamming lane reads frontierK deep; Hybrid fuses before the
//       frame drop while CorpusOnly filters its lane lists first.
//   (c) shape_anti_similar/large | UnionBest MatrixAware question, at
//       `.bitmapOnly` and `.full`: the pool holds every lane's proposals
//       before the caps, the tie window applies to it, and only the `.full`
//       hits carry bodies.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Recall late hydration agrees with the Rust golden", .serialized)
struct RecallLateHydrationAgreementTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    func open() async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "late-hydration-\(UUID().uuidString)")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        return (kit, handle)
    }

    func frame(_ content: String, room: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
                     addedBy: "late-hydration-tests", embeddingModelID: "test-model-v1")
    }

    func request(
        mode: GLKRecallMode, scoring: GLKRecallScoring, level: HydrationLevel, limit: Int, query: String
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: level, ordering: .byEventTimeDesc),
            mode: mode, scoring: scoring, limit: limit, fallback: .allowDegraded,
            queryText: query, origin: .internal)
    }

    /// `(label, has a body)` per hit, labels from the captured ids.
    func labelled(_ result: GLKRecallResult, _ ids: [String]) -> [(String, Bool)] {
        let label = Dictionary(uniqueKeysWithValues: ids.enumerated().map { ($0.element, "d\($0.offset)") })
        return result.hits.map { (label[$0.id] ?? "unlabelled", !($0.drawer?.content.isEmpty ?? true)) }
    }
}
