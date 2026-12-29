import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

@Suite(.serialized) struct CrossEncoderJudgeV2IntegrationTests {
    typealias Previous = CrossEncoderJudgeIntegrationTests
    struct Vectors: Decodable {
        struct Chunk: Decodable {
            let text: String
            let inputIDs: [Int32]
            enum CodingKeys: String, CodingKey { case text, inputIDs = "input_ids" }
        }
        struct Row: Decodable {
            let rowID: String, text: String, claim: String
            let overLimit: Bool
            let chunks: [Chunk]
            let pTrue: Double?
            enum CodingKeys: String, CodingKey { case rowID = "row_id", text, claim, overLimit = "over_limit", chunks, pTrue = "p_true" }
        }
        let cases: [Row], extraCases: [Row]
        enum CodingKeys: String, CodingKey { case cases, extraCases = "extra_cases" }
        var rows: [Row] { cases + extraCases }
    }
    struct Edges: Decodable {
        struct Row: Decodable { let text: String, sentences: [String], chunks: [String] }
        let packing: [Row]
    }
    static func hash(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }
    static func vectors(_ name: String) throws -> Vectors { try JSONDecoder().decode(Vectors.self, from: Previous.fixture(name)) }
    static func chunks(_ row: Vectors.Row, tokenizer: CrossEncoderTokenizer) -> [String] {
        let sentences = CrossEncoderJudgeText.splitSentences(row.text, format: .chunkmaxV2)
        return CrossEncoderJudgeText.packChunks(sentences, size: 400, count: { tokenizer.encode($0).count })
    }
    static func checkIDs(_ row: Vectors.Row, tokenizer: CrossEncoderTokenizer) {
        let actual = chunks(row, tokenizer: tokenizer)
        #expect(actual == row.chunks.map(\.text), "\(row.rowID)")
        for (text, chunk) in zip(actual, row.chunks) {
            #expect(tokenizer.pairIDs(text, row.claim, maxTokens: 512) == chunk.inputIDs, "\(row.rowID)")
        }
    }

    @Test func fixturePins() throws {
        for (name, expected) in [
            ("cross_encoder_judge_j_v23_int4_coreai.json", "a4c2502205a178bed7ba6d97c4f6e69ea7ad55baa2d550f1266f8d2fe61f0faf"),
            ("cross_encoder_judge_j_v30_int4_coreai.json", "9a45b79c361e3353908f6d1136224563df73db04873d846d543f6c9c89a75b68"),
            ("cross_encoder_judge_j_v23_int4_onnx.json", "dc52497b8bce46969066f5d83fa0a5b85327e18da7d50d8435b89946c074cc26"),
            ("cross_encoder_judge_j_v30_int4_onnx.json", "703e99039b1a088fff722b07f870224384c13be869bbf58f34b3ea942c3f61ec"),
            ("cross_encoder_tokenizer_edges_v2.json", "4c74bbe3c9b67c97bf9edbba8e9b4e4c367d8df708551b904c9f4b4bd47309cc")
        ] { #expect(try Self.hash(Previous.fixture(name)) == expected, "\(name)") }
    }

    @Test(arguments: ["cross_encoder_judge_j_v23_int4_coreai.json", "cross_encoder_judge_j_v23_int4_onnx.json"])
    func v23VectorChunksAndIDs(name: String) async throws {
        let tokenizer = try Previous.tokenizer()
        let rows = try Self.vectors(name).rows
        let overLimit = try #require(rows.first { $0.rowID == "extra:claim-over-limit" && $0.overLimit })
        for row in rows where !row.overLimit { Self.checkIDs(row, tokenizer: tokenizer) }
        let scorer = Previous.Scorer([0.5])
        let judge = CrossEncoderJudge(tokenizer: tokenizer, scorer: scorer, maxTokens: 512, format: .chunkmaxV2, rungs: [64, 128, 256, 512])
        await #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens 512")) {
            _ = try await judge.score(JudgeClaim.candidate(overLimit.claim), spanText: overLimit.text)
        }
        #expect(await scorer.recorded().isEmpty)
    }

    @Test func edgePacking() throws {
        let edges = try JSONDecoder().decode(Edges.self, from: Previous.fixture("cross_encoder_tokenizer_edges_v2.json"))
        let tokenizer = try Previous.tokenizer()
        #expect(!edges.packing.isEmpty)
        for row in edges.packing {
            let sentences = CrossEncoderJudgeText.splitSentences(row.text, format: .chunkmaxV2)
            #expect(sentences == row.sentences, "\(row.text)")
            #expect(CrossEncoderJudgeText.packChunks(sentences, size: 400, count: { tokenizer.encode($0).count }) == row.chunks, "\(row.text)")
        }
    }

    @Test func v23RungFeedsAndOverLimit() async throws {
        let tokenizer = try Previous.tokenizer()
        let scorer = Previous.Scorer([0.5])
        let judge = CrossEncoderJudge(tokenizer: tokenizer, scorer: scorer, maxTokens: 512, format: .chunkmaxV2, rungs: [64, 128, 256, 512])
        for row in try Self.vectors("cross_encoder_judge_j_v23_int4_coreai.json").rows {
            let before = await scorer.recorded().count
            if row.overLimit {
                await #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens 512")) { _ = try await judge.score(JudgeClaim.candidate(row.claim), spanText: row.text) }
                #expect(await scorer.recorded().count == before, "\(row.rowID)")
                continue
            }
            _ = try await judge.score(JudgeClaim.candidate(row.claim), spanText: row.text)
            let calls = Array(await scorer.recorded().dropFirst(before))
            #expect(calls.count == row.chunks.count, "\(row.rowID)")
            for (call, chunk) in zip(calls, row.chunks) {
                let rung = try #require([64, 128, 256, 512].first { $0 >= chunk.inputIDs.count })
                #expect(call.0 == chunk.inputIDs + Array(repeating: 0, count: rung - chunk.inputIDs.count), "\(row.rowID)")
                #expect(call.1 == Array(repeating: Float(1), count: chunk.inputIDs.count) + Array(repeating: Float(0), count: rung - chunk.inputIDs.count), "\(row.rowID)")
            }
        }
    }

    @Test(.serialized, arguments: [
        ("MOOT_CROSS_ENCODER_JUDGE_V23_COREAI", "cross_encoder_judge_j_v23_int4_coreai.json", "a4c2502205a178bed7ba6d97c4f6e69ea7ad55baa2d550f1266f8d2fe61f0faf"),
        ("MOOT_CROSS_ENCODER_JUDGE_V30_COREAI", "cross_encoder_judge_j_v30_int4_coreai.json", "9a45b79c361e3353908f6d1136224563df73db04873d846d543f6c9c89a75b68")
    ]) func realPackage(env: String, fixture: String, pin: String) async throws {
        try await Self.checkPackage(env: env, fixture: fixture, pin: pin, expectedUnit: .gpu)
    }

    @Test(.serialized, arguments: [
        ("MOOT_CROSS_ENCODER_JUDGE_V23_FP16_COREAI", "2cea33937a8ede69ec9f1435a39c9908d82ab408a534e3c1e7b7a97828b16c5c"),
        ("MOOT_CROSS_ENCODER_JUDGE_V24_FP16_COREAI", "9fb70e44dbe083d706140c67bdbbc2da11a674099bf9c0ab8976f4fde9ac3320")
    ]) func fp16Package(env: String, pin: String) async throws {
        try await Self.checkPackage(env: env, fixture: "", pin: pin, expectedUnit: .neuralEngine)
    }

    static func checkPackage(env: String, fixture: String, pin: String, expectedUnit: ModelComputeUnit) async throws {
        guard let path = ProcessInfo.processInfo.environment[env], !path.isEmpty else { return }
        let root = URL(fileURLWithPath: path)
        let lab = JudgeLabDirectory.url(package: root.lastPathComponent)
        if lab == nil { print("\(env): MOOT_JUDGE_LAB_DIR is unset or empty; lab-evidence checks skipped") }
        let referenceData = try lab.map { try Data(contentsOf: $0.appendingPathComponent("reference_vectors.json")) }
        if let referenceData { #expect(Self.hash(referenceData) == pin) }
        let package = try FactJudgePackage(directory: root, templateSHA256: "951be323c25a741a36792f487226e214dc23903cba122a5a70a3f78c5757673a")
        let tokenizer = try CrossEncoderTokenizer(url: root.appendingPathComponent("tokenizer.json"))
        if env == "MOOT_CROSS_ENCODER_JUDGE_V30_COREAI" {
            let onnx = try Self.vectors("cross_encoder_judge_j_v30_int4_onnx.json")
            #expect(!onnx.cases.isEmpty)
            for row in onnx.rows where !row.overLimit {
                Self.checkIDs(row, tokenizer: tokenizer)
                print("J-v30-int4-onnx \(row.rowID) checked \(row.chunks.count) chunks with J-v30 coreai tokenizer")
            }
        }
        let vectors = try fixture.isEmpty
            ? referenceData.map { try JSONDecoder().decode(Vectors.self, from: $0) } : Self.vectors(fixture)
        guard let vectors else {
            print("\(env): no lab reference_vectors.json, so nothing is scored and no placement is recorded")
            return
        }
        for row in vectors.rows {
            let candidate = try JudgeClaim.candidate(row.claim)
            if row.overLimit {
                do {
                    _ = try await package.judge.judge(candidate, spanText: row.text, source: .localOnly)
                    Issue.record("\(row.rowID): over-limit claim was not refused")
                } catch FactExtractionError.inferenceFailed(let reason) {
                    #expect(reason.hasPrefix("cross-encoder judge: claim is "), "\(row.rowID): \(reason)")
                    #expect(reason.hasSuffix(" tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"), "\(row.rowID): \(reason)")
                } catch {
                    Issue.record("\(row.rowID): \(error)")
                }
                print("\(root.lastPathComponent) \(row.rowID) first=refusal-checked second=not-scored reference=none |diff|=n/a")
                continue
            }
            Self.checkIDs(row, tokenizer: tokenizer)
            let first: FactJudgment
            do {
                first = try await package.judge.judge(candidate, spanText: row.text, source: .localOnly)
            } catch {
                Issue.record("\(row.rowID): first score failed: \(error)")
                return
            }
            let second = try await package.judge.judge(candidate, spanText: row.text, source: .localOnly)
            guard case .local(let a) = first, case .local(let b) = second else { Issue.record("non-local judgment for \(row.rowID)"); continue }
            #expect(a == b, "\(row.rowID): first \(a), second \(b)")
            let expected = try #require(row.pTrue, "\(row.rowID)")
            print("\(root.lastPathComponent) \(row.rowID) first=\(a) second=\(b) reference=\(expected) |diff|=\(abs(a - expected))")
            #expect(abs(a - expected) <= 0.01, "\(row.rowID): \(a) vs \(expected)")
            #expect(abs(b - expected) <= 0.01, "\(row.rowID): \(b) vs \(expected)")
        }
        // gpuFirstModels is empty in tests. The placement read is the newest judge placement, which is this
        // package's only when this test runs alone under the filter: serialization keeps it newest within this
        // suite, but other suites may load a judge in between.
        let placement = try #require(ModelPlacements.shared.all().first { $0.model == "cross-encoder judge" })
        print("cross-encoder judge requested=\(placement.requestedUnit.rawValue) loaded_on=\(placement.unit.rawValue)")
        #expect(placement.requestedUnit == expectedUnit, "\(env): requested unit")
        #expect(placement.unit == expectedUnit, "\(env): loaded unit")
    }
}
