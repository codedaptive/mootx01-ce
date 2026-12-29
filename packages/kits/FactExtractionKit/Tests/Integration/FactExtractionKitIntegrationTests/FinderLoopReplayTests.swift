import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders

@Suite struct FinderLoopReplayTests {
    struct Vector: Decodable {
        struct Rules: Decodable { let eps: Double; let joiner: String }
        let params: Params
        let rules: Rules
        let cases: [LoopCase]
    }
    struct Params: Codable {
        let reference_commit: String
        let window_tokens, step_words: Int
        let peak_mode: String
        let peak_height, peak_prominence, peak_z: Double
        let shrink_sides: String
        let trim_words: Int
        let drop_rule: String
        let drop: Double
        let payload_budget, max_targets: Int
    }
    struct LoopCase: Decodable {
        struct Inputs: Decodable {
            struct Score: Decodable { let lo, hi: Int; let p: [String: Double] }
            struct Finder: Decodable { let text: String; let tokens: Int }
            struct Input: Decodable { let kind, text: String; let tokens: Int }
            let text: String
            let scores: [Score]
            let finder_tokens: [Finder]
            let input_tokens: [Input]
            let left_out: [String: Int]
        }
        struct Expected: Decodable {
            struct Peak: Decodable { let kind: String; let window: Int; let score: Double }
            struct Ask: Decodable { let lo, hi: Int; let score: Double }
            struct Shrink: Decodable { let kind: String; let window: Int; let asks: [Ask]; let result: Ask }
            struct Block: Decodable { let kind: String; let start, end, lo, hi, targets: Int }
            struct Payload: Decodable {
                let kind: String; let pieces: [[Int]]; let text: String
                let input_tokens, targets: Int; let oversize, over_targets: Bool
            }
            let words, first_wave: [[Int]]
            let peaks: [Peak]; let shrink: [Shrink]; let blocks: [Block]
            let left_out: [String: Int]; let payloads: [Payload]
        }
        let memory_id: String
        let inputs: Inputs
        let expected: Expected
    }

    static func replay(_ item: LoopCase, parameters: FactFinderLoopParameters) async throws {
        let input = item.inputs
        let scores: [[Int]: [String: Double]] = Dictionary(uniqueKeysWithValues: input.scores.map {
            (s: LoopCase.Inputs.Score) -> ([Int], [String: Double]) in ([s.lo, s.hi], s.p)
        })
        let finderCounts: [[UInt8]: Int] = Dictionary(uniqueKeysWithValues: input.finder_tokens.map {
            (f: LoopCase.Inputs.Finder) -> ([UInt8], Int) in ([UInt8](f.text.utf8), f.tokens)
        })
        let inputCounts: [[[UInt8]]: Int] = Dictionary(uniqueKeysWithValues: input.input_tokens.map {
            (i: LoopCase.Inputs.Input) -> ([[UInt8]], Int) in ([[UInt8](i.kind.utf8), [UInt8](i.text.utf8)], i.tokens)
        })
        let result = try await FactFinderLoop.run(text: input.text, parameters: parameters,
            leftOutKinds: Set<String>(input.left_out.keys),
            score: { (windows: [FactFinderLoopWindow]) async throws -> [[String: Double]] in
                try windows.map { (window: FactFinderLoopWindow) throws -> [String: Double] in
                    guard let scores = scores[[window.lo, window.hi]] else {
                        throw FactExtractionError.invalidRequest("\(item.memory_id): missing score span (\(window.lo), \(window.hi))")
                    }
                    return scores
                }
            }, finderTokens: { (text: String) throws -> Int in
                guard let count = finderCounts[[UInt8](text.utf8)] else {
                    throw FactExtractionError.invalidRequest("\(item.memory_id): missing finder text \(text)")
                }
                return count
            }, inputTokens: { (kind: String, text: String) throws -> Int in
                guard let count = inputCounts[[[UInt8](kind.utf8), [UInt8](text.utf8)]] else {
                    throw FactExtractionError.invalidRequest("\(item.memory_id): missing input (\(kind), \(text))")
                }
                return count
            })
        let expected = item.expected
        #expect(result.words.map { (w: FactFinderLoopWord) -> [Int] in [w.start, w.end] } == expected.words, "\(item.memory_id)")
        #expect(result.firstWave.map { (w: FactFinderLoopWindow) -> [Int] in [w.lo, w.hi] } == expected.first_wave, "\(item.memory_id)")
        #expect(result.peaks.count == expected.peaks.count, "\(item.memory_id)")
        for (a, b) in zip(result.peaks, expected.peaks) {
            #expect([UInt8](a.kind.utf8) == [UInt8](b.kind.utf8) && a.window == b.window && a.score == b.score, "\(item.memory_id)")
        }
        #expect(result.shrink.count == expected.shrink.count, "\(item.memory_id)")
        for (a, b) in zip(result.shrink, expected.shrink) {
            #expect([UInt8](a.kind.utf8) == [UInt8](b.kind.utf8) && a.window == b.window, "\(item.memory_id)")
            #expect(a.asks.count == b.asks.count, "\(item.memory_id)")
            for (x, y) in zip(a.asks, b.asks) { #expect(x.lo == y.lo && x.hi == y.hi && x.score == y.score, "\(item.memory_id)") }
            #expect(a.result.lo == b.result.lo && a.result.hi == b.result.hi && a.result.score == b.result.score, "\(item.memory_id)")
        }
        #expect(result.blocks.count == expected.blocks.count, "\(item.memory_id)")
        for (a, b) in zip(result.blocks, expected.blocks) {
            #expect([UInt8](a.kind.utf8) == [UInt8](b.kind.utf8) && a.start == b.start && a.end == b.end && a.lo == b.lo && a.hi == b.hi && a.targets == b.targets, "\(item.memory_id)")
        }
        #expect(result.leftOut == expected.left_out, "\(item.memory_id)")
        #expect(result.payloads.count == expected.payloads.count, "\(item.memory_id)")
        for (a, b) in zip(result.payloads, expected.payloads) {
            #expect([UInt8](a.kind.utf8) == [UInt8](b.kind.utf8) && a.pieces.map { (w: FactFinderLoopWindow) -> [Int] in [w.lo, w.hi] } == b.pieces, "\(item.memory_id)")
            #expect([UInt8](a.text.utf8) == [UInt8](b.text.utf8) && a.inputTokens == b.input_tokens && a.targets == b.targets && a.oversize == b.oversize && a.overTargets == b.over_targets, "\(item.memory_id)")
        }
    }

    static func environment() -> URL? {
        guard let path = ProcessInfo.processInfo.environment["MOOT_FINDER_LOOP_RUN"], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    @Test(.enabled(if: environment() != nil, "set MOOT_FINDER_LOOP_RUN to the finder loop run folder"))
    func fullRunReplay() async throws {
        let root = try #require(Self.environment())
        let params = try FactFinderLoopParameters(data: Data(contentsOf: root.appendingPathComponent("PARAMS.json")))
        let stream = try CaseStream(url: root.appendingPathComponent("vectors/vectors.json"))
        defer { try? stream.file.close() }
        try stream.beginCases()
        var count = 0
        while let bytes = try stream.nextCase() {
            let item = try JSONDecoder().decode(LoopCase.self, from: bytes)
            try await Self.replay(item, parameters: params)
            count += 1
        }
        #expect(count == 40)
        let vector = try JSONDecoder().decode(Vector.self, from: stream.metadata())
        #expect(try params == FactFinderLoopParameters(data: JSONEncoder().encode(vector.params)))
    }

    final class CaseStream {
        let file: FileHandle
        var buffer = Data()
        var offset = 0
        var prefix = Data()

        init(url: URL) throws { file = try FileHandle(forReadingFrom: url) }

        func byte() throws -> UInt8? {
            if offset == buffer.count {
                buffer = try file.read(upToCount: 65536) ?? Data()
                offset = 0
                if buffer.isEmpty { return nil }
            }
            let value = buffer[offset]
            offset += 1
            return value
        }

        func beginCases() throws {
            let marker = Data("\"cases\":[".utf8)
            while let value = try byte() {
                prefix.append(value)
                if prefix.suffix(marker.count) == marker { return }
            }
            throw FactExtractionError.invalidRequest("vectors: missing cases array")
        }

        func nextCase() throws -> Data? {
            var first = try byte()
            while let value = first, value == 32 || value == 10 || value == 13 || value == 9 || value == 44 {
                first = try byte()
            }
            guard let first else { throw FactExtractionError.invalidRequest("vectors: truncated cases") }
            if first == 93 { return nil }
            guard first == 123 else { throw FactExtractionError.invalidRequest("vectors: expected case object") }
            var data = Data([first])
            var depth = 1
            var inString = false
            var escaped = false
            while let value = try byte() {
                data.append(value)
                if inString {
                    if escaped { escaped = false }
                    else if value == 92 { escaped = true }
                    else if value == 34 { inString = false }
                } else if value == 34 { inString = true }
                else if value == 123 { depth += 1 }
                else if value == 125 {
                    depth -= 1
                    if depth == 0 { return data }
                }
            }
            throw FactExtractionError.invalidRequest("vectors: truncated case object")
        }

        func metadata() throws -> Data {
            var data = prefix
            data.append(93)
            while let value = try byte() { data.append(value) }
            return data
        }
    }
}
