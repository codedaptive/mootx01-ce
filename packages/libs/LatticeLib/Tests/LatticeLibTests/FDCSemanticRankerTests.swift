import Foundation
import Testing
@testable import LatticeLib

private struct SemanticFixture: Decodable {
    struct Candidate: Decodable {
        let code: String
        let score: Int64
        let matchedFeatures: Int

        private enum CodingKeys: String, CodingKey {
            case code, score
            case matchedFeatures = "matched_features"
        }
    }

    struct Decision: Decodable {
        let code: String
        let mainClass: String
        let score: Int64
        let runnerUpScore: Int64
        let matchedFeatures: Int

        private enum CodingKeys: String, CodingKey {
            case code, score
            case mainClass = "main_class"
            case runnerUpScore = "runner_up_score"
            case matchedFeatures = "matched_features"
        }
    }

    struct Vector: Decodable {
        let input: String
        let candidates: [Candidate]
        let decision: Decision?
        let finalCode: String

        private enum CodingKeys: String, CodingKey {
            case input, candidates, decision
            case finalCode = "final_code"
        }
    }

    let modelSHA256: String
    let modelVersion: String
    let vectors: [Vector]

    private enum CodingKeys: String, CodingKey {
        case vectors
        case modelSHA256 = "model_sha256"
        case modelVersion = "model_version"
    }
}

/// The model magic, byte for byte. Equal to `Array("FDCSMR1\0".utf8)` in
/// FDCSemanticRanker.swift. Written out here so the layout tests do not reuse the private constant.
private let fdcSemanticModelMagic: [UInt8] = [0x46, 0x44, 0x43, 0x53, 0x4D, 0x52, 0x31, 0x00]

/// Appends `value` as little-endian bytes, the byte order of every integer in the model file.
private func appendLittleEndian<T: FixedWidthInteger>(_ value: T, to bytes: inout [UInt8]) {
    for shift in 0..<(T.bitWidth / 8) {
        bytes.append(UInt8(truncatingIfNeeded: value >> (shift * 8)))
    }
}

/// A model in the shipped layout: magic, three u32 header counts, (featureCount + 1) u32 offsets,
/// entryCount u16 code indices, entryCount u8 weights, and nothing after. The defaults are the
/// synthetic valid vector (2 features, 3 codes, 3 entries), so each rejection case changes
/// one field.
private struct SyntheticModel {
    var magic = fdcSemanticModelMagic
    var featureCount: UInt32 = 2
    var codeCount: UInt32 = 3
    var entryCount: UInt32 = 3
    var offsets: [UInt32] = [0, 1, 3]
    var codeIndices: [UInt16] = [0, 2, 1]
    var weights: [UInt8] = [5, 1, 9]

    var bytes: [UInt8] {
        var out = magic
        appendLittleEndian(featureCount, to: &out)
        appendLittleEndian(codeCount, to: &out)
        appendLittleEndian(entryCount, to: &out)
        for offset in offsets {
            appendLittleEndian(offset, to: &out)
        }
        for index in codeIndices {
            appendLittleEndian(index, to: &out)
        }
        out += weights
        return out
    }
}

/// Fields returned by the reference reader.
private struct ReferenceModel {
    let featureCount: Int
    let codeCount: Int
    let entryCount: Int
    let offsets: [UInt32]
    let codeIndices: [UInt16]
    let weights: [UInt8]
}

/// Plain per-value reader for the shipped layout, from byte 0. It shares no code with
/// `decodeModel`, so agreement between the two is evidence rather than a tautology. Returns nil
/// when the byte count is not the one the header counts imply.
private func referenceDecode(_ bytes: [UInt8]) -> ReferenceModel? {
    guard bytes.count >= 20 else { return nil }
    func u32(at start: Int) -> UInt32 {
        var value: UInt32 = 0
        for byte in 0..<4 {
            value |= UInt32(bytes[start + byte]) << (8 * byte)
        }
        return value
    }
    let featureCount = Int(u32(at: 8))
    let codeCount = Int(u32(at: 12))
    let entryCount = Int(u32(at: 16))
    guard bytes.count == 20 + 4 * (featureCount + 1) + 3 * entryCount else { return nil }

    var position = 20
    var offsets: [UInt32] = []
    for _ in 0...featureCount {
        offsets.append(u32(at: position))
        position += 4
    }
    var codeIndices: [UInt16] = []
    for _ in 0..<entryCount {
        codeIndices.append(UInt16(bytes[position]) | (UInt16(bytes[position + 1]) << 8))
        position += 2
    }
    var weights: [UInt8] = []
    for _ in 0..<entryCount {
        weights.append(bytes[position])
        position += 1
    }
    return ReferenceModel(
        featureCount: featureCount,
        codeCount: codeCount,
        entryCount: entryCount,
        offsets: offsets,
        codeIndices: codeIndices,
        weights: weights)
}

/// True when `decodeModel` returns nil for these bytes and counts.
private func isRejected(
    _ data: Data, featureCount: Int = 2, codeCount: Int = 3, entryCount: Int = 3
) -> Bool {
    FDCSemanticRanker.decodeModel(
        data, featureCount: featureCount, codeCount: codeCount, entryCount: entryCount) == nil
}

// Kept tests block on the one-time FDC build in FDCRuntime.swift (FDC.bundle).
// Serializing this suite caps the shared test threads it can hold to one.
@Suite("FDC semantic micro-ranker", .serialized)
struct FDCSemanticRankerTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    private func resourceURL(
        _ name: String,
        extension fileExtension: String,
        sourceFile: String = #filePath
    ) -> URL {
        URL(fileURLWithPath: sourceFile)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Sources/LatticeLib/Resources/\(name).\(fileExtension)")
    }

    private func loadFixture(sourceFile: String = #filePath) throws -> SemanticFixture {
        let url = URL(fileURLWithPath: sourceFile)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("rust/tests/fixtures/fdc_semantic_conformance.json")
        return try JSONDecoder().decode(SemanticFixture.self, from: Data(contentsOf: url))
    }

    @Test("Swift and Rust share exact top-k, hierarchy, and final-code vectors")
    func semanticConformance() throws {
        // slow: end-to-end product validation (FDC build)
        let fixture = try loadFixture()
        #expect(FDC.semanticModelVersion == fixture.modelVersion)
        #expect(FDC.semanticModelSHA256 == fixture.modelSHA256)
        #expect(!fixture.vectors.isEmpty)

        for vector in fixture.vectors {
            let expectedCandidates = vector.candidates.map {
                FDCSemanticCandidate(
                    code: $0.code, score: $0.score, matchedFeatures: $0.matchedFeatures)
            }
            #expect(FDC.semanticCandidates(vector.input, limit: 3) == expectedCandidates)

            let expectedDecision = vector.decision.map {
                FDCSemanticDecision(
                    code: $0.code,
                    mainClass: $0.mainClass,
                    score: $0.score,
                    runnerUpScore: $0.runnerUpScore,
                    matchedFeatures: $0.matchedFeatures)
            }
            #expect(FDC.semanticDecision(vector.input) == expectedDecision)
            #expect(FDC.encode(vector.input) == vector.finalCode)
        }
    }

    @Test("query repetition cannot change semantic ranking")
    func repetitionInvariant() throws {
        // slow: end-to-end product validation (shipped ranker model load)
        // FDC.decodeSemanticRanker() hashes and decodes the whole shipped model;
        // the invariant is checked on that model. When the bundle is available,
        // FDC.semanticCandidates forwards to this ranker's rank method.
        let ranker = try #require(FDC.decodeSemanticRanker())
        #expect(
            ranker.rank("mortgage lender credit", limit: 8)
                == ranker.rank("mortgage mortgage lender credit", limit: 8))
    }

    @Test("model loader rejects bytes that do not match pinned SHA-256")
    func modelHashValidation() throws {
        // slow: end-to-end product validation (shipped ranker model SHA-256)
        // Both loads hash all 3.7 MiB against the pinned SHA-256 (SubstrateKernel,
        // FDCSemanticRanker.swift:42,141); a corrupted model still needs a
        // full-length hash to be rejected.
        let metadata = try Data(contentsOf: resourceURL("FDCSemanticRanker", extension: "json"))
        let model = try Data(contentsOf: resourceURL("FDCSemanticRanker", extension: "bin"))
        #expect(FDCSemanticRanker(metadataData: metadata, modelData: model) != nil)
        var corrupted = model
        corrupted[corrupted.index(before: corrupted.endIndex)] ^= 1
        #expect(FDCSemanticRanker(metadataData: metadata, modelData: corrupted) == nil)
    }

    @Test("bulk model decode equals a per-value reference decode of the shipped bundle")
    func decodeModelMatchesReferenceOnShippedBundle() throws {
        // slow: end-to-end product validation (shipped ranker model decode)
        // Every entry of the 3.7 MiB shipped model is decoded twice, by decodeModel
        // and by the independent per-value reader, so a sample would not prove the point.
        // This test calls decodeModel directly, so the SHA-256 pass that init? runs
        // first (the cost in modelHashValidation) is not repeated.
        let metadataData = try Data(contentsOf: resourceURL("FDCSemanticRanker", extension: "json"))
        let modelData = try Data(contentsOf: resourceURL("FDCSemanticRanker", extension: "bin"))
        let metadata = try JSONDecoder().decode(FDCSemanticRanker.Metadata.self, from: metadataData)

        let bytes = [UInt8](modelData)
        #expect(Array(bytes.prefix(8)) == fdcSemanticModelMagic)
        guard let reference = referenceDecode(bytes) else {
            Issue.record("the shipped model's byte count does not match its header counts")
            return
        }
        #expect(reference.featureCount == metadata.featureCount)
        #expect(reference.codeCount == metadata.codeCount)
        #expect(reference.entryCount == metadata.entryCount)

        guard let decoded = FDCSemanticRanker.decodeModel(
            modelData,
            featureCount: metadata.featureCount,
            codeCount: metadata.codeCount,
            entryCount: metadata.entryCount
        ) else {
            Issue.record("decodeModel rejected the shipped model")
            return
        }
        #expect(decoded.offsets.count == metadata.featureCount + 1)
        #expect(decoded.codeIndices.count == metadata.entryCount)
        #expect(decoded.weights.count == metadata.entryCount)
        // Compared as Bools so a mismatch does not print arrays of about a million entries.
        let offsetsMatch = decoded.offsets == reference.offsets
        let codeIndicesMatch = decoded.codeIndices == reference.codeIndices
        let weightsMatch = decoded.weights == reference.weights
        #expect(offsetsMatch, "offsets differ from the reference decode")
        #expect(codeIndicesMatch, "codeIndices differ from the reference decode")
        #expect(weightsMatch, "weights differ from the reference decode")
    }

    @Test("bulk model decode reads the little-endian model layout")
    func decodeModelReadsSyntheticLayout() {
        let model = SyntheticModel()
        // The expected layout for the synthetic vector, written out byte by byte.
        let expected: [UInt8] = [
            0x46, 0x44, 0x43, 0x53, 0x4D, 0x52, 0x31, 0x00,  // "FDCSMR1\0"
            0x02, 0x00, 0x00, 0x00,  // featureCount 2
            0x03, 0x00, 0x00, 0x00,  // codeCount 3
            0x03, 0x00, 0x00, 0x00,  // entryCount 3
            0x00, 0x00, 0x00, 0x00,  // offsets[0] = 0
            0x01, 0x00, 0x00, 0x00,  // offsets[1] = 1
            0x03, 0x00, 0x00, 0x00,  // offsets[2] = 3
            0x00, 0x00,  // codeIndices[0] = 0
            0x02, 0x00,  // codeIndices[1] = 2
            0x01, 0x00,  // codeIndices[2] = 1
            0x05, 0x01, 0x09,  // weights 5, 1, 9
        ]
        #expect(model.bytes == expected)

        guard let decoded = FDCSemanticRanker.decodeModel(
            Data(model.bytes), featureCount: 2, codeCount: 3, entryCount: 3
        ) else {
            Issue.record("decodeModel rejected the synthetic valid model")
            return
        }
        #expect(decoded.offsets == [0, 1, 3])
        #expect(decoded.codeIndices == [0, 2, 1])
        #expect(decoded.weights == [5, 1, 9])
    }

    @Test("bulk model decode rejects each malformed model layout")
    func decodeModelRejectsMalformedLayouts() {
        // The unmodified vector must decode, so each rejection below is caused by its one change.
        #expect(!isRejected(Data(SyntheticModel().bytes)), "baseline synthetic model must decode")

        var flippedMagic = SyntheticModel()
        flippedMagic.magic[0] ^= 0x01
        #expect(isRejected(Data(flippedMagic.bytes)), "magic byte 0 flipped")

        var featureHeader = SyntheticModel()
        featureHeader.featureCount = 3
        #expect(isRejected(Data(featureHeader.bytes)), "header featureCount 3 != passed 2")

        var codeHeader = SyntheticModel()
        codeHeader.codeCount = 4
        #expect(isRejected(Data(codeHeader.bytes)), "header codeCount 4 != passed 3")

        var entryHeader = SyntheticModel()
        entryHeader.entryCount = 4
        #expect(isRejected(Data(entryHeader.bytes)), "header entryCount 4 != passed 3")

        var firstOffset = SyntheticModel()
        firstOffset.offsets = [1, 1, 3]
        #expect(isRejected(Data(firstOffset.bytes)), "offsets[0] = 1")

        var lastOffset = SyntheticModel()
        lastOffset.offsets = [0, 1, 2]
        #expect(isRejected(Data(lastOffset.bytes)), "offsets.last = 2 != entryCount 3")

        // featureCount 3 keeps every offset at or below entryCount, so the decrease is the
        // only fault.
        var decreasing = SyntheticModel()
        decreasing.featureCount = 3
        decreasing.offsets = [0, 2, 1, 3]
        #expect(isRejected(Data(decreasing.bytes), featureCount: 3), "offsets decrease 2 -> 1")

        var codeIndex = SyntheticModel()
        codeIndex.codeIndices = [0, 3, 1]
        #expect(isRejected(Data(codeIndex.bytes)), "codeIndex 3 == codeCount 3")

        var zeroWeight = SyntheticModel()
        zeroWeight.weights = [5, 0, 9]
        #expect(isRejected(Data(zeroWeight.bytes)), "weight 0")

        let valid = SyntheticModel().bytes
        #expect(isRejected(Data(valid.dropLast())), "one byte short")
        #expect(isRejected(Data(valid + [0x00])), "one trailing byte")
        #expect(isRejected(Data()), "empty data")
    }

    @Test("feature extraction pins non-ASCII boundaries and input caps")
    func featureContractEdges() {
        #expect(
            FDCSemanticRanker.features("caf biology", dimension: 16_384)
                == FDCSemanticRanker.features("caf\u{e9} biology", dimension: 16_384))
        let prefix = (0..<300).map { "term\($0)" }.joined(separator: " ")
        #expect(
            FDCSemanticRanker.features(prefix, dimension: 16_384)
                == FDCSemanticRanker.features(prefix + " ignoredtail", dimension: 16_384))
    }

    @Test("opt-in semantic classification throughput benchmark")
    func throughputBenchmark() throws {
        guard ProcessInfo.processInfo.environment["BENCHMARK_FDC_SEMANTIC"] == "1" else {
            return
        }
        let vectors = try loadFixture().vectors
        _ = FDC.encode(vectors[0].input)
        var checksum = 0
        let elapsed = ContinuousClock().measure {
            for index in 0..<1_000 {
                checksum += FDC.encode(vectors[index % vectors.count].input)?.count ?? 0
            }
        }
        #expect(checksum > 0)
        print("FDC semantic Swift release: 1000 classifications in \(elapsed)")
    }
}
