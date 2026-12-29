// FormalConceptsTests+Attributes.swift
//
// FormalConceptsTests: the attribute spine of FormalConcepts (trust and
// lattice grouping, anchor omission, clearance scoping, filing facets).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension FormalConceptsTests {

    // CK-FA-6 — DISCOVERY: cross-room grouping by trust + lattice.
    //
    // Two drawers filed DIFFERENTLY (different room, kind, channel) but
    // sharing the discovery spine — same trust, same UDC, same Wikidata QID
    // — fuse into one concept. This proves concepts emerge from about-ness
    // (lattice) and provenance (trust), not from where the drawers were
    // filed. (Trust is the capture-time default `verbatim`; the full trust
    // vocabulary, including non-default values, is asserted directly in
    // CK-FA-7 directly validates non-default trust vocabulary via the builder.)
    @Test("two differently-filed drawers sharing trust + lattice land in one concept")
    func discoveryGroupsByTrustAndLattice() async throws {
        let handle = makeTestHandle()
        let d1 = makeCategorizedTestDrawer(0, room: "study", udc: "530", qid: "Q11397")
        let id1 = d1.id
        let d2 = makeCategorizedTestDrawer(1, room: "work", kind: .code, channel: .voiced, udc: "530", qid: "Q11397")
        let id2 = d2.id
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [d2, d1] })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 2, maxIntentSize: 8, maxConcepts: 16),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(input: input, estate: handle, reads: fake)

        // The concept spanning both drawers carries the shared spine.
        let spine = out.concepts.first { Set($0.extentDrawerIDs) == Set([id1, id2]) }
        let concept = try #require(spine, "a concept spanning both drawers must exist")
        #expect(concept.support == 2)
        #expect(concept.intent.contains("locus.trust=verbatim"))
        #expect(concept.intent.contains("locus.udc=530"))
        #expect(concept.intent.contains("locus.qid=Q11397"))
        // Grouping is by the spine, not filing: facets the two drawers
        // disagree on cannot appear in the shared intent. The room
        // attribute carries parentNodeId, so check no
        // locus.room= entry appears at all (the two drawers have
        // different parentNodeIds).
        #expect(!concept.intent.contains { $0.hasPrefix("locus.room=") })
        #expect(!concept.intent.contains("locus.kind=prose"))
        #expect(!concept.intent.contains("locus.kind=code"))
    }

    // CK-FA-7 — ANCHOR OMISSION + trust vocabulary (direct builder unit
    // test). The estate forbids an empty `udcCode` at capture (spec I-5), so
    // the unanchored-udc case is exercised by building the FormalContext row
    // directly. An absent anchor is OMITTED, never emitted as an empty
    // attribute; a present anchor and a non-default trust map to their
    // canonical label values (the case-name rule in FormalConcepts.swift;
    // SPEC § 4.3 facets).
    @Test("absent anchors omit udc/qid; present anchors and trust map canonically")
    func anchorOmissionAndTrustVocabulary() {
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // Unanchored: empty udc, nil qid, default (verbatim) trust.
        let unanchored = Drawer(
            content: "x", parentNodeId: "node-void",
            addedBy: "t", filedAt: now,
            embeddingModelID: "v1", udcCode: "", wikidataQID: nil)
        let bare = formalAttributesForDrawer(unanchored)
        #expect(!bare.contains { $0.key == "udc" }, "empty udcCode emits no udc attribute")
        #expect(!bare.contains { $0.key == "qid" }, "nil wikidataQID emits no qid attribute")
        #expect(bare.contains { $0.key == "trust" && $0.value == "verbatim" })

        // Anchored + non-default trust (canonical = raw 3 at adjective bits 18–23).
        let anchored = Drawer(
            content: "y", parentNodeId: "node-lab",
            addedBy: "t", filedAt: now,
            embeddingModelID: "v1",
            adjectiveBitmap: Int64(Trust.canonical.rawValue) << 18,
            udcCode: "530", wikidataQID: "Q11397")
        let full = formalAttributesForDrawer(anchored)
        #expect(full.contains { $0.key == "udc" && $0.value == "530" })
        #expect(full.contains { $0.key == "qid" && $0.value == "Q11397" })
        #expect(full.contains { $0.key == "trust" && $0.value == "canonical" })
    }

    // CK-FA-8 — CLEARANCE: recall is the clearance gate. Two recalls at
    // different sensitivity ceilings yield different concept sets — a
    // secret-only concept is unreachable for the lower-clearance caller.
    @Test("different sensitivity ceilings produce different concept sets")
    func clearanceScopesConcepts() async throws {
        let handle = makeTestHandle()
        let open = (0..<2).map { makeCategorizedTestDrawer($0, room: "open") }
        let secret = (2..<4).map { makeCategorizedTestDrawer($0, room: "vault", sensitivity: .secret) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, frame in
            guard frame.filterChain.count == 2 else { return [] }
            switch (frame.filterChain[0], frame.filterChain[1]) {
            case (.unconfirmed, .sensitivityAtMost(.normal)): return Array(open.reversed())
            case (.unconfirmed, .sensitivityAtMost(.secret)): return Array((open + secret).reversed())
            default: return []
            }
        })

        func run(_ ceiling: AdjectiveSensitivity) async throws -> FormalConcepts.Output {
            try await FormalConcepts().run(
                input: .init(
                    frame: LocusKit.RecallFrame(
                        filterChain: [.unconfirmed, .sensitivityAtMost(ceiling)]),
                    miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 16),
                    now: Date(timeIntervalSince1970: 1_700_000_000)),
                estate: handle, reads: fake)
        }
        let low = try await run(.normal)
        let high = try await run(.secret)

        func hasSecret(_ o: FormalConcepts.Output) -> Bool {
            o.concepts.contains { $0.intent.contains("locus.sensitivity=secret") }
        }
        #expect(!hasSecret(low))
        #expect(hasSecret(high))
        #expect(low.drawerCount < high.drawerCount)
    }

    // CK-FA-9: the filing facets are retained as attributes
    // (they act as tiebreakers).
    @Test("filing facets (kind/channel/room) still appear as attributes")
    func filingFacetsRetained() async throws {
        let handle = makeTestHandle()
        let studyDrawer = makeCategorizedTestDrawer(0, room: "study", kind: .code, channel: .voiced, udc: "600")
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [studyDrawer] })

        let input = FormalConcepts.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
            miner: .init(minSupport: 1, maxIntentSize: 8, maxConcepts: 16),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await FormalConcepts().run(input: input, estate: handle, reads: fake)

        let allAttrs = Set(out.concepts.flatMap { $0.intent })
        #expect(allAttrs.contains("locus.kind=code"))
        #expect(allAttrs.contains("locus.channel=voiced"))
        #expect(allAttrs.contains("locus.room=\(studyDrawer.parentNodeId)"))
    }
}
