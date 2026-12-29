import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders

@Suite struct FactFinderLoopConformanceTests {
    static let base = """
    {"reference_commit":"fixture-commit","window_tokens":6,"step_words":2,"peak_mode":"height",
     "peak_height":0.5,"peak_prominence":0.1,"peak_z":2.0,"shrink_sides":"both","trim_words":1,
     "drop_rule":"step","drop":0.5,"payload_budget":14,"max_targets":2}
    """

    static func parameters(_ replacements: [String: String] = [:]) throws -> FactFinderLoopParameters {
        var text = base
        let originals = ["peak_mode": "\"height\"", "peak_prominence": "0.1", "peak_z": "2.0",
                         "shrink_sides": "\"both\"", "drop_rule": "\"step\"", "drop": "0.5",
                         "payload_budget": "14", "max_targets": "2"]
        for (key, value) in replacements {
            text = text.replacingOccurrences(of: "\"\(key)\":\(originals[key]!)", with: "\"\(key)\":\(value)")
        }
        return try FactFinderLoopParameters(data: Data(text.utf8))
    }

    @Test func parameterRefusals() throws {
        let prefix = "invalid finder loop parameters: "
        let base = Self.base
        let cases: [(String, String)] = [
            ("[]", "not a well-formed JSON object"),
            ("{\"drop\":1,\"drop\":2}", "not a well-formed JSON object"),
            (base.replacingOccurrences(of: "\"drop\":0.5", with: "\"drop\":0.5,\"z\":1,\"a\":1"), "unknown blanks: a, z"),
            (base.replacingOccurrences(of: "\"drop\":0.5,", with: ""), "unfilled blanks: drop (Q-625-SETTING)"),
            (base.replacingOccurrences(of: "\"drop\":0.5", with: "\"drop\":null"), "unfilled blanks: drop (Q-625-SETTING)"),
            (base.replacingOccurrences(of: "\"drop\":0.5", with: "\"drop\":null,\"z\":1"), "unknown blanks: z; unfilled blanks: drop (Q-625-SETTING)"),
            (base.replacingOccurrences(of: "\"window_tokens\":6", with: "\"window_tokens\":10.0"), "window_tokens must be an int at least 1"),
            (base.replacingOccurrences(of: "\"window_tokens\":6", with: "\"window_tokens\":true"), "window_tokens must be an int at least 1"),
            (base.replacingOccurrences(of: "\"window_tokens\":6", with: "\"window_tokens\":0"), "window_tokens must be an int at least 1"),
            (base.replacingOccurrences(of: "\"drop\":0.5", with: "\"drop\":true"), "drop must be a number"),
            (base.replacingOccurrences(of: "\"drop\":0.5", with: "\"drop\":-1"), "drop must not be negative or NaN"),
            (base.replacingOccurrences(of: "fixture-commit", with: ""), "reference_commit must be a non-empty string"),
            (base.replacingOccurrences(of: "fixture-commit", with: " \\t"), "reference_commit must be a non-empty string"),
            (base.replacingOccurrences(of: "\"peak_mode\":\"height\"", with: "\"peak_mode\":\"bad\""), "peak_mode must be one of height, zscore"),
            (base.replacingOccurrences(of: "\"shrink_sides\":\"both\"", with: "\"shrink_sides\":\"bad\""), "shrink_sides must be one of left, right, both"),
            (base.replacingOccurrences(of: "\"drop_rule\":\"step\"", with: "\"drop_rule\":\"bad\""), "drop_rule must be one of step, peak")
        ]
        for (json, reason) in cases {
            #expect(throws: FactExtractionError.invalidRequest(prefix + reason)) {
                try FactFinderLoopParameters(data: Data(json.utf8))
            }
        }
    }

    @Test func allIntegerAndNumberBlanksAreValidatedInOrder() throws {
        let integers = [("window_tokens", "6"), ("step_words", "2"), ("trim_words", "1"),
                        ("payload_budget", "14"), ("max_targets", "2")]
        for (name, original) in integers {
            for bad in ["0", "10.0", "1e1", "true"] {
                let json = Self.base.replacingOccurrences(of: "\"\(name)\":\(original)", with: "\"\(name)\":\(bad)")
                #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters: \(name) must be an int at least 1")) {
                    try FactFinderLoopParameters(data: Data(json.utf8))
                }
            }
        }
        for (name, original) in [("drop", "0.5"), ("peak_height", "0.5"), ("peak_prominence", "0.1"), ("peak_z", "2.0")] {
            let json = Self.base.replacingOccurrences(of: "\"\(name)\":\(original)", with: "\"\(name)\":true")
            #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters: \(name) must be a number")) {
                try FactFinderLoopParameters(data: Data(json.utf8))
            }
        }
        let invalidBoth = Self.base.replacingOccurrences(of: "\"window_tokens\":6", with: "\"window_tokens\":0")
            .replacingOccurrences(of: "\"step_words\":2", with: "\"step_words\":0")
        #expect(throws: FactExtractionError.invalidRequest("invalid finder loop parameters: window_tokens must be an int at least 1")) {
            try FactFinderLoopParameters(data: Data(invalidBoth.utf8))
        }
    }

    @Test func wordsUseScalarOffsetsAndOnlyFourCuts() {
        let words = FactFinderLoop.words(text: "\t😀e\u{301}\r\nx\u{00a0}y z")
        #expect(words.map { [$0.start, $0.end] } == [[1, 4], [6, 9], [10, 11]])
        #expect(FactFinderLoop.words(text: " \t\r\n").isEmpty)
        #expect(FactFinderLoop.words(text: "").isEmpty)
    }

    @Test func singleOverWidthWordStaysInWave() throws {
        let text = "elephant cat"
        let words = FactFinderLoop.words(text: text)
        let wave = try FactFinderLoop.firstWave(text: text, words: words, windowTokens: 2, stepWords: 1, finderTokens: { $0 == "elephant" ? 8 : 1 })
        #expect(wave.map { [$0.lo, $0.hi] } == [[0, 1], [1, 2]])
    }

    @Test func endAndPlateauPeaks() throws {
        let peaks = FactFinderLoop.peaks(scores: [["a": 0.8], ["a": 0.2], ["a": 0.9], ["a": 0.9], ["a": 0.1]], parameters: try Self.parameters())
        #expect(peaks.map(\.window) == [0, 2])
        #expect(peaks.map(\.score) == [0.8, 0.9])
    }

    @Test func flatProminenceIsZero() throws {
        let scores = [["a": 0.8], ["a": 0.8]]
        #expect(FactFinderLoop.peaks(scores: scores, parameters: try Self.parameters()).isEmpty)
        #expect(FactFinderLoop.peaks(scores: scores, parameters: try Self.parameters(["peak_prominence": "0"])).map(\.window) == [0])
    }

    @Test func shrinkStepAndPeakUseDifferentBaselines() async throws {
        let windows = [FactFinderLoopWindow(lo: 0, hi: 4)]
        let peaks = [FactFinderLoopPeak(kind: "a", window: 0, score: 1.0)]
        let score: ([FactFinderLoopWindow]) async throws -> [[String: Double]] = { asks in
            asks.map { ["a": $0.lo == 1 ? 0.8 : 0.6] }
        }
        let step = try await FactFinderLoop.shrink(peaks: peaks, windows: windows,
            parameters: Self.parameters(["shrink_sides": "\"left\"", "drop": "0.3"]), score: score)
        let peak = try await FactFinderLoop.shrink(peaks: peaks, windows: windows,
            parameters: Self.parameters(["shrink_sides": "\"left\"", "drop_rule": "\"peak\"", "drop": "0.3"]), score: score)
        #expect(step[0].result.lo == 3 && step[0].result.hi == 4 && step[0].result.score == 0.6)
        #expect(peak[0].result.lo == 1 && peak[0].result.hi == 4 && peak[0].result.score == 0.8)
        #expect(peak[0].asks.map { [$0.lo, $0.hi] } == [[1, 4], [2, 4]])
    }

    actor ScoreRounds {
        var rounds: [[[Int]]] = []
        func score(_ windows: [FactFinderLoopWindow]) -> [[String: Double]] {
            rounds.append(windows.map { [$0.lo, $0.hi] })
            return windows.map { _ in ["a": 0.1, "b": 0.1] }
        }
    }

    @Test func shrinkBatchesPeaksInOrderAndTriesBothSides() async throws {
        let rounds = ScoreRounds()
        let result = try await FactFinderLoop.shrink(
            peaks: [FactFinderLoopPeak(kind: "a", window: 0, score: 1), FactFinderLoopPeak(kind: "b", window: 1, score: 1)],
            windows: [FactFinderLoopWindow(lo: 0, hi: 3), FactFinderLoopWindow(lo: 2, hi: 5)],
            parameters: Self.parameters(), score: { await rounds.score($0) })
        #expect(await rounds.rounds == [[[1, 3], [3, 5]], [[0, 2], [2, 4]]])
        #expect(result.map(\.kind) == ["a", "b"])
        #expect(result.map { [$0.result.lo, $0.result.hi] } == [[0, 3], [2, 5]])
    }

    @Test func shrinkRightTrimsOnlyRight() async throws {
        let result = try await FactFinderLoop.shrink(peaks: [FactFinderLoopPeak(kind: "a", window: 0, score: 1)],
            windows: [FactFinderLoopWindow(lo: 0, hi: 3)],
            parameters: Self.parameters(["shrink_sides": "\"right\"", "drop": "0.5"]),
            score: { asks in asks.map { ["a": $0.hi == 2 ? 0.8 : 0.1] } })
        #expect(result[0].asks.map { [$0.lo, $0.hi] } == [[0, 2], [0, 1]])
        #expect(result[0].result.lo == 0 && result[0].result.hi == 2 && result[0].result.score == 0.8)
    }

    @Test func scoreCountMismatchIsRefused() async throws {
        await #expect(throws: FactExtractionError.invalidRequest("finder loop scores differ from the windows asked")) {
            try await FactFinderLoop.shrink(peaks: [FactFinderLoopPeak(kind: "a", window: 0, score: 1)],
                windows: [FactFinderLoopWindow(lo: 0, hi: 2)], parameters: Self.parameters(), score: { _ in [] })
        }
    }

    @Test func firstWaveScoreCountMismatchIsRefused() async throws {
        await #expect(throws: FactExtractionError.invalidRequest("finder loop scores differ from the windows asked")) {
            try await FactFinderLoop.run(text: "a", parameters: Self.parameters(), leftOutKinds: [],
                score: { _ in [] }, finderTokens: { _ in 1 }, inputTokens: { _, _ in 1 })
        }
    }

    @Test func packingKeepsFlaggedBlocksAloneAndEmitsOnKindChange() throws {
        let blocks = [
            FactFinderLoopBlock(kind: "a", start: 0, end: 1, lo: 0, hi: 1, targets: 1),
            FactFinderLoopBlock(kind: "a", start: 2, end: 3, lo: 1, hi: 2, targets: 1),
            FactFinderLoopBlock(kind: "a", start: 4, end: 5, lo: 2, hi: 3, targets: 3),
            FactFinderLoopBlock(kind: "a", start: 6, end: 7, lo: 3, hi: 4, targets: 1),
            FactFinderLoopBlock(kind: "b", start: 8, end: 9, lo: 4, hi: 5, targets: 1)
        ]
        let payloads = try FactFinderLoop.pack(text: "a b c d e", blocks: blocks,
            parameters: Self.parameters(["payload_budget": "3", "max_targets": "2"]),
            inputTokens: { _, text in text.contains("b") ? 4 : 1 })
        #expect(payloads.map(\.text) == ["a", "b", "c", "d", "e"])
        #expect(payloads.map(\.kind) == ["a", "a", "a", "a", "b"])
        #expect(payloads.map(\.targets) == [1, 1, 3, 1, 1])
        #expect(payloads.map(\.oversize) == [false, true, false, false, false])
        #expect(payloads.map(\.overTargets) == [false, false, true, false, false])
    }

    @Test func zscoreUsesPopulationDeviation() throws {
        let params = try Self.parameters(["peak_mode": "\"zscore\"", "peak_z": "1.3"])
        let peaks = FactFinderLoop.peaks(scores: [["a": 0.0], ["a": 0.0], ["a": 1.0]], parameters: params)
        #expect(peaks.map(\.window) == [2])
        #expect(FactFinderLoop.peaks(scores: [["a": 1.0], ["a": 1.0]], parameters: params).isEmpty)
    }
}
