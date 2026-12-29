// RecallFetchPlanTests.swift
//
// The PLAN stage of the union-best recall (RECALL-PLAN-01): one cell test per
// formula, the question and no-question proposal sets, the named-scope scan,
// the encoder ablation key, the fetch key's lexical depth, the rerank
// directive, the developer-log plan, the by-door selector and its manifest
// word, the table algebra and the proposal mask. Pure: no estate is opened.
// Rust twin: tests/recall_plan_tests.rs.

import Testing
import Foundation
import LocusKit
import SynapseKit
@testable import GeniusLocusKit

@Suite("RecallFetchPlan: the needs table per technique")
struct RecallFetchPlanTests {

    private static let k = 64

    private func key(lexicalDepth: Int = SpanRerankStage.lexicalDepth) -> RecallFetchKey {
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .raw, limit: 10, fallback: .allowDegraded,
            queryText: "q", origin: .internal)
        return RecallFetchKey(estate: UUID(uuidString: "00000000-0000-0000-0000-000000000001")!,
                              request: request, frontierK: Self.k, bm25ListCap: Self.k, lexicalDepth: lexicalDepth,
                              binaryMetric: .binary(.hamming), floatMetric: .cosine)
    }

    /// A question over a fully wired estate: corpus, vector store, engram,
    /// fingerprint and span encoder present; `.raw` scoring; a `.full` frame.
    private func inputs(scoring: GLKRecallScoring = .raw) -> RecallFetchPlan.Inputs {
        RecallFetchPlan.Inputs(
            frontierK: Self.k, scoring: scoring, hydration: .full,
            shapeFormula: nil, shapeParameters: [:], door: nil, byDoor: nil,
            manifestFormula: nil, manifestParameters: [:], developerLog: false, rerankApply: false,
            corpusPresent: true, vectorStorePresent: true, hasQueryText: true,
            queryEngramPresent: true, queryFingerprintPresent: true, scopeNamed: false,
            spanAvailable: true, fetchKey: key(), lexicalDepth: SpanRerankStage.lexicalDepth)
    }

    /// What each formula's cells must hold under `inputs()`: the span column
    /// pool-wide, the ratings read, the cross scope. Spelled out per formula
    /// so a change to `readsSpan` or `readsCross` shows here.
    private static let expected: [RecallFormula: (span: Bool, ratings: Bool, cross: RecallCrossScope)] = [
        .weighted: (true, true, .off),
        .raw: (false, false, .off),
        .discriminative: (false, false, .off),
        .rrf: (true, false, .off),
        .lexical: (false, false, .off),
        .logBlend: (true, false, .off),
        .rankConsensus: (true, false, .budgetSlice),
        // The cross column is on, and the cross pool orders rows by their
        // best lane rank (span included), so span is filled pool-wide.
        .crossRerank: (true, false, .budgetSlice),
        .logAgreement: (true, false, .budgetSlice),
        .softOr: (true, false, .budgetSlice),
        .softAnd: (true, false, .budgetSlice),
        .evidence: (true, false, .budgetSlice),
    ]

    @Test("every formula's cells", arguments: RecallFormula.allCases)
    func cellsPerFormula(formula: RecallFormula) throws {
        var i = inputs()
        i.manifestFormula = formula
        let plan = RecallFetchPlan.make(i)
        let want = try #require(Self.expected[formula])
        #expect(plan.techniques.count == 1 && plan.selectedTechnique.formula == formula)
        let n = plan.needs
        #expect(n.propose == [.bm25, .hamming, .dense, .fingerprint, .graph],
                "\(formula): a question proposes from every query lane and the graph, never the frame scan")
        #expect(n.depth[.bm25] == SpanRerankStage.lexicalDepth && n.depth[.dense] == Self.k
                && n.depth[.hamming] == Self.k && n.depth[.graph] == GeniusLocusKit.graphExpansionTotalCap)
        for column in [RecallSignal.bm25, .hamming, .dense, .matrix, .graphScore, .preference] {
            #expect(n.fill.contains(column), "\(formula): \(column) is filled for every row")
        }
        #expect(n.fill.contains(.span) == want.span, "\(formula): span pool-wide")
        #expect(n.fill.contains(.ratings) == want.ratings, "\(formula): ratings")
        #expect(n.crossScope == want.cross, "\(formula): cross scope")
        #expect(n.fill.contains(.cross) == (want.cross != .off))
        #expect(n.bodies.contains(.tieRows) && n.bodies.contains(.mmrRows) && n.bodies.contains(.returnedRows))
        #expect(n.bodies.contains(.crossRows) == (want.cross != .off))
        #expect(!n.fill.contains(.locus) && !n.log)
        #expect(plan.selectedTechnique.proposeFrom == ["bm25": SpanRerankStage.lexicalDepth, "hamming": Self.k,
                                                       "dense": Self.k, "graph": GeniusLocusKit.graphExpansionTotalCap])
    }

    @Test("the lexical depth input sets the BM25 proposal depth")
    func lexicalDepthSetsBM25ProposalDepth() {
        var i = inputs()
        i.lexicalDepth = 7
        let plan = RecallFetchPlan.make(i)
        #expect(plan.needs.depth[.bm25] == 7)
        #expect(plan.selectedTechnique.proposeFrom?["bm25"] == 7)
    }

    @Test("two fetch keys that differ only in lexical depth are different keys")
    func fetchKeyCarriesLexicalDepth() {
        #expect(key(lexicalDepth: 7) != key(lexicalDepth: 1000))
        #expect(key(lexicalDepth: 7) == key(lexicalDepth: 7))
    }

    @Test("without a question the frame scan proposes and no query lane runs")
    func noQuestionProposesFromTheFrameScan() {
        var i = inputs()
        i.hasQueryText = false
        i.queryEngramPresent = false
        i.queryFingerprintPresent = false
        let n = RecallFetchPlan.make(i).needs
        #expect(n.propose == [.locus, .graph])
        #expect(n.depth[.locus] == Self.k)
        #expect(!n.fill.contains(.span), "no query text, no span")
    }

    @Test("under a question a named scope runs the frame scan without proposing from it")
    func namedScopeRunsTheScanWithoutProposing() {
        var i = inputs()
        i.scopeNamed = true
        let n = RecallFetchPlan.make(i).needs
        #expect(n.fill.contains(.locus))
        #expect(!n.propose.contains(.locus))
    }

    @Test("matrixAware scoring fills span for every formula: span presence sets the MMR's similarity scale")
    func matrixAwareFillsSpan() {
        for formula in RecallFormula.allCases {
            var i = inputs(scoring: .matrixAware)
            i.manifestFormula = formula
            #expect(RecallFetchPlan.make(i).needs.fill.contains(.span), "\(formula)")
        }
    }

    @Test("signal:encoder at 0 (no span source) turns the span cell off for every formula")
    func encoderAblationTurnsSpanOff() {
        for formula in RecallFormula.allCases {
            var i = inputs(scoring: .matrixAware)
            i.manifestFormula = formula
            i.spanAvailable = false
            #expect(!RecallFetchPlan.make(i).needs.fill.contains(.span), "\(formula)")
        }
    }

    @Test("a rerank directive of apply scores the cross column on the budget slice")
    func rerankDirectiveTurnsCrossOn() {
        var i = inputs()
        i.rerankApply = true
        let n = RecallFetchPlan.make(i).needs
        #expect(n.crossScope == .budgetSlice)
        #expect(n.bodies.contains(.crossRows))
        #expect(n.fill.contains(.span), "the cross pool reads the span order")
    }

    @Test("developer log: every formula is a technique, every cell on, cross on the whole pool")
    func developerLogPlansEveryFormula() {
        var i = inputs()
        i.developerLog = true
        i.manifestFormula = .lexical
        let plan = RecallFetchPlan.make(i)
        #expect(plan.techniques.map(\.formula) == RecallFormula.allCases)
        #expect(plan.selectedTechnique.formula == .lexical)
        #expect(plan.needs.crossScope == .wholePool)
        #expect(plan.needs.fill.isSuperset(of: [.bm25, .hamming, .dense, .matrix, .graphScore, .preference,
                                                 .span, .cross, .ratings, .bodies]))
        #expect(plan.needs.log)
        // Every technique proposes from the same lanes: the masks are equal.
        #expect(Set(plan.techniques.map { $0.proposeFrom ?? [:] }).count == 1)
    }

    @Test("by-door: the door's nibble selects the formula; 0 falls to the manifest; the Shape wins")
    func byDoorResolution() throws {
        // recall_precise is door 2: nibble 4 = rrf (1 weighted, 2 raw, 3 discriminative, 4 rrf).
        let word: Int64 = 4 << (4 * 2)
        var i = inputs()
        i.byDoor = word
        i.door = "recall_precise"
        i.manifestFormula = .lexical
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .rrf)
        i.door = "memory_search"
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .lexical, "nibble 0: the manifest default")
        i.door = nil
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .lexical, "no door: no nibble")
        i.door = "a_future_recipe"
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .lexical, "an unknown door: no nibble")
        i.manifestFormula = nil
        i.door = "memory_search"
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .raw, "no manifest: the .raw scoring default")
        i.door = "recall_precise"
        i.shapeFormula = .logBlend
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .logBlend, "the Shape's formula wins")
    }

    @Test("door index: thirteen doors at fixed indexes, recall_composed at 12, 13 to 15 unassigned")
    func doorIndexTable() {
        let doors = ["memory_search", "recall_shaped", "recall_precise", "recall_temporal", "recall_walk",
                     "recall_connected", "recall_distilled", "recall_vague", "recall_similar", "recall_scoped",
                     "memory_recall_transcript", "synthesize", "recall_composed"]
        #expect(RecallFetchPlan.doorIndex.count == 13)
        for (index, door) in doors.enumerated() { #expect(RecallFetchPlan.doorIndex[door] == index, "\(door)") }
        #expect(Set(RecallFetchPlan.doorIndex.values) == Set(0...12), "13 to 15 stay reserved")
        // The composed door reads its own nibble: 4 = rrf at nibble 12.
        var i = inputs()
        i.byDoor = 4 << (4 * 12)
        i.manifestFormula = .lexical
        i.door = "recall_composed"
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .rrf)
        i.door = "synthesize"
        #expect(RecallFetchPlan.make(i).selectedTechnique.formula == .lexical, "door 11's nibble is 0")
    }

    @Test("by-door: values 1 to 12 are the library in declaration order, 13 to 15 are refused naming the key")
    func byDoorNibbleValues() throws {
        for (offset, formula) in RecallFormula.allCases.enumerated() {
            #expect(try RecallFetchPlan.byDoorFormula(Int64(offset + 1), door: 0) == formula)
        }
        #expect(try RecallFetchPlan.byDoorFormula(0, door: 0) == nil)
        for reserved in 13...15 {
            #expect(throws: RecallFetchPlan.ReservedByDoorNibble(
                        key: "recall_formula_by_door", door: 3, value: reserved)) {
                _ = try RecallFetchPlan.byDoorFormula(Int64(reserved) << 12, door: 3)
            }
        }
        // The top nibble (door 15) reads through the sign bit: 0xC... = 12 = evidence.
        let top = Int64(bitPattern: 0xC000_0000_0000_0000)
        #expect(try RecallFetchPlan.byDoorFormula(top, door: 15) == .evidence)
    }

    @Test("by-door: a reserved nibble falls to the next source and records the stage")
    func byDoorReservedNibbleDegrades() {
        var i = inputs()
        i.byDoor = 14 << (4 * 1)
        i.door = "recall_shaped"
        i.manifestFormula = .lexical
        let plan = RecallFetchPlan.make(i)
        #expect(plan.selectedTechnique.formula == .lexical)
        #expect(plan.degradedStages == ["recall_formula_by_door"])
    }

    @Test("the manifest word parses as a decimal Int64 or a 0x hex pattern; anything else is absent")
    func byDoorWordParsing() {
        #expect(RecallFetchPlan.parseByDoorWord("1024") == 1024)
        #expect(RecallFetchPlan.parseByDoorWord(" 0x400 ") == 0x400)
        #expect(RecallFetchPlan.parseByDoorWord("0xFFFFFFFFFFFFFFFF") == -1)
        #expect(RecallFetchPlan.parseByDoorWord("0x") == nil)
        #expect(RecallFetchPlan.parseByDoorWord("0x1FFFFFFFFFFFFFFFF") == nil)
        #expect(RecallFetchPlan.parseByDoorWord("rrf") == nil)
    }

    @Test("union takes every cell of both tables; minus names what a cached table lacks")
    func needsAlgebra() {
        var raw = inputs()
        raw.manifestFormula = .raw
        var weighted = inputs()
        weighted.manifestFormula = .weighted
        let a = RecallFetchPlan.make(raw).needs
        let b = RecallFetchPlan.make(weighted).needs
        let u = a.union(b)
        #expect(u.fill.isSuperset(of: a.fill) && u.fill.isSuperset(of: b.fill))
        #expect(b.minus(a).fill == [.span, .ratings], "weighted adds span and ratings to a raw fetch")
        #expect(a.minus(b).isEmpty, "a weighted fetch covers a raw one")
        #expect(u.minus(u).isEmpty)
    }

    @Test("a technique's proposal mask admits a row ranked within a proposing lane's depth")
    func proposalMask() {
        var rows = RecallCandidateBuffer(capacity: 3)
        for id in ["a", "b", "c"] {
            rows.merge(hit: RecallHit(id: id, drawer: nil, sources: [], score: .locus(0), explanation: []),
                       sourceBit: RecallCandidateBuffer.bitCorpusBM25)
        }
        rows.recordLaneRanks(["a": ["bm25": 1], "b": ["dense": 2], "c": ["bm25": 9]])
        let lexicalOnly = RecallTechnique(formula: .lexical, parameters: [:], proposeFrom: ["bm25": 5], needs: .empty)
        #expect(lexicalOnly.proposes(0, in: rows))
        #expect(!lexicalOnly.proposes(1, in: rows), "a row only the dense lane ranked is outside a bm25-only set")
        #expect(!lexicalOnly.proposes(2, in: rows), "a bm25 rank past the depth is outside the set")
        let unmasked = RecallTechnique(formula: .lexical, parameters: [:], proposeFrom: nil, needs: .empty)
        #expect((0..<3).allSatisfy { unmasked.proposes($0, in: rows) })
    }
}
