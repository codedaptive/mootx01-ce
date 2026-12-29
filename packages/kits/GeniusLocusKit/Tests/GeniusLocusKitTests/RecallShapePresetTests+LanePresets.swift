// RecallShapePresetTests+LanePresets.swift
// RecallShapePresetTests: lane steering presets (suite declared in RecallShapePresetTests.swift).

import Testing
import GeniusLocusKit

extension RecallShapePresetTests {
    @Test("no_encoder skips the stage through signal:encoder only")
    func noEncoder() throws {
        let s = try #require(RecallShape.preset("no_encoder"))
        #expect(s.laneWeights == [RecallShape.SignalKey.encoder: 0])
        #expect(s.weight(for: RecallShape.SignalKey.vector) == 0, "the vector column stays at its default")
        #expect(!RecallShape.presetDescription("no_encoder").isEmpty)
    }

    @Test("precise amplifies lexical + field and narrows the frontier")
    func precise() throws {
        let s = try #require(RecallShape.preset("precise"))
        #expect(s.weight(for: "bm25") > 1.0)
        #expect(s.weight(for: "dense") > 1.0)
        #expect(s.effectiveFrontierK(engineDefault: 200) == RecallShape.frontierKFloor)
    }

    @Test("conceptual amplifies distributional lanes and damps the keyword lane")
    func conceptual() throws {
        let s = try #require(RecallShape.preset("conceptual"))
        #expect(s.weight(for: RecallShape.DenseSignal.randomIndexing) > 1.0)
        let bm25 = s.weight(for: "bm25")
        #expect(bm25 < 1.0 && bm25 > 0.0)
    }

    @Test("broad forwards all retrieval lanes and widens to the ceiling")
    func broad() throws {
        let s = try #require(RecallShape.preset("broad"))
        #expect(s.weight(for: "locus") > 1.0)
        #expect(s.weight(for: "bm25") > 1.0)
        #expect(s.weight(for: "hamming") > 1.0)
        #expect(s.weight(for: "dense") > 1.0)
        #expect(s.effectiveFrontierK(engineDefault: 64) == RecallShape.frontierKCeiling)
    }

    @Test("lexical excludes the vector lanes (==0, not merely absent)")
    func lexical() throws {
        let s = try #require(RecallShape.preset("lexical"))
        #expect(s.weight(for: "bm25") > 1.0)
        #expect(s.weight(for: "dense") == 0.0)
        #expect(s.weight(for: "hamming") == 0.0)
    }

    @Test("not_lexical excludes keyword + field, leaves others neutral")
    func notLexical() throws {
        let s = try #require(RecallShape.preset("not_lexical"))
        #expect(s.weight(for: "bm25") == 0.0)
        #expect(s.weight(for: "locus") == 1.0)
    }

    @Test("associative amplifies RI + NMF and widens")
    func associative() throws {
        let s = try #require(RecallShape.preset("associative"))
        #expect(s.weight(for: RecallShape.DenseSignal.randomIndexing) > 1.0)
        #expect(s.effectiveFrontierK(engineDefault: 64) == RecallShape.frontierKCeiling)
    }

    @Test("consensus forwards every dense signal and narrows")
    func consensus() throws {
        let s = try #require(RecallShape.preset("consensus"))
        for key in RecallShape.DenseSignal.all {
            #expect(s.weight(for: key) > 0.0)
        }
        #expect(s.effectiveFrontierK(engineDefault: 200) == RecallShape.frontierKFloor)
    }

    @Test("forward presets isolate one dense signal, excluding the siblings")
    func forwardPresets() throws {
        let ri = try #require(RecallShape.preset("ri_forward"))
        #expect(ri.weight(for: RecallShape.DenseSignal.randomIndexing) > 1.0)
        // The sibling LSA lane is zeroed so only RI's geometry votes.
        #expect(ri.laneWeights == [
            RecallShape.DenseSignal.randomIndexing: 1.5,
            RecallShape.DenseSignal.lsa: 0,
        ])
    }

    @Test("fast keeps the hamming lane only")
    func fast() throws {
        let s = try #require(RecallShape.preset("fast"))
        #expect(s.weight(for: "hamming") > 1.0)
        #expect(s.weight(for: "dense") == 0.0)
    }

    @Test("matrix-column presets amplify their column")
    func matrixColumns() throws {
        #expect(try #require(RecallShape.preset("structural")).weight(for: "locus") > 1.0)
        #expect(try #require(RecallShape.preset("temporal")).weight(for: "temporal") > 1.0)
        #expect(try #require(RecallShape.preset("connection")).weight(for: "graph") > 1.0)
        #expect(try #require(RecallShape.preset("field")).weight(for: "coOccurrence") > 1.0)
        #expect(try #require(RecallShape.preset("preference")).weight(for: "preference") > 1.0)
    }

    @Test("anti_redundant inverts FDC and suppresses BM25/Hamming lexical duplicates")
    func antiRedundant() throws {
        let s = try #require(RecallShape.preset("anti_redundant"))
        // BM25 and Hamming are suppressed so lexical near-duplicates cannot dominate.
        #expect(s.weight(for: "bm25") < 0)
        #expect(s.weight(for: "hamming") < 0)
        // Frontier narrowed to the floor so the engine does not haul a wide pool of duplicates.
        #expect(s.effectiveFrontierK(engineDefault: 200) == RecallShape.frontierKFloor)
    }

    @Test("session_hybrid amplifies bm25 + dense + temporal for session-granularity recall")
    func sessionHybrid() throws {
        let s = try #require(RecallShape.preset("session_hybrid"))
        // bm25 amplified — keyword matching for conversation fragments.
        #expect(s.weight(for: "bm25") > 1.0)
        // dense amplified — semantic similarity within the session window.
        #expect(s.weight(for: "dense") > 1.0)
        // temporal amplified — recency within the session window.
        #expect(s.weight(for: "temporal") > 1.0)
        // No lanes are excluded — session_hybrid is additive over balanced.
        #expect(s.weight(for: "locus") == 1.0)
        #expect(s.weight(for: "hamming") == 1.0)
        // Description is present in the catalog.
        #expect(!RecallShape.presetDescription("session_hybrid").isEmpty)
    }

    @Test("leave-one-out is reachable by zeroing one dense lane")
    func leaveOneOut() throws {
        let base = try #require(RecallShape.preset("consensus"))
        var weights = base.laneWeights
        weights[RecallShape.DenseSignal.randomIndexing] = 0
        let ablated = RecallShape(laneWeights: weights, frontierK: base.frontierK)
        #expect(ablated.weight(for: RecallShape.DenseSignal.randomIndexing) == 0.0)
        #expect(ablated.weight(for: "dense") == 1.0)
    }
}
