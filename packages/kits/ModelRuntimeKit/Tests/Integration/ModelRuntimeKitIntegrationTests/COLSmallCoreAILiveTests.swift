#if os(macOS) && canImport(CoreAI)
import CryptoKit
import Foundation
import Testing
import ModelRuntimeKit
import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport

/// Opt-in check of the model lab's COL small fp16 Core AI package through the
/// product backend: the hi/lo split ids in, the record's keep sets out.
///
///   MOOT_COL_SMALL_COREAI_ASSET  the model.aimodel directory (the suite runs only when set)
///   MOOT_COL_SMALL_TOKENIZER     tokenizer.json
///   MOOT_COL_SMALL_BUDGET        cl100k_base.tiktoken
///   MOOT_RECEIPT_HOLD_SECONDS    optional: seconds to keep running windows after the checks,
///                                so the lab's footprint sampler sees the loaded peak
///
/// make test-one DIR=packages/kits/ModelRuntimeKit GROUP=integration \
///   SWIFT_TEST_ARGS="--filter colSmallFp16ScoresTheRecordTexts"
@Suite("COL small fp16 Core AI live check", .processQuiet(.shared),
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"] != nil))
struct COLSmallCoreAILiveTests {
    /// The three texts of the lab record ane-forms/COL-small-ane-fp16-m10-mini.json: their ids
    /// (from the record's inputs npz) and the positions whose engine keep_logit is above 0.
    private static let records: [(ids: [Int], kept: Set<Int>)] = [
        // "Bob moved to Austin in March 2024 and started work at the lab."
        ([101, 13583, 13059, 10114, 18846, 10106, 11144, 22171, 11011, 10111, 13457, 11424, 10160, 10105,
          93409, 119, 102], [1, 2, 4, 6, 7, 8, 10, 11, 14, 16]),
        // "The span encoder turns each span into one vector for search."
        ([101, 10117, 51551, 10110, 54261, 10129, 37374, 11948, 51551, 10708, 10464, 46514, 10142, 22419,
          119, 102], [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15]),
        // "What did Bob decide about the Neural Engine on Thursday?"
        ([101, 12489, 12172, 13583, 19068, 10978, 10105, 46437, 13600, 43765, 10135, 67067, 136, 102],
         [3, 4, 7, 8, 9, 11, 13]),
    ]

    @Test func colSmallFp16ScoresTheRecordTexts() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: try #require(environment["MOOT_COL_SMALL_COREAI_ASSET"]), isDirectory: true)
        let tokenizer = URL(fileURLWithPath: try #require(environment["MOOT_COL_SMALL_TOKENIZER"]))
        let budget = URL(fileURLWithPath: try #require(environment["MOOT_COL_SMALL_BUDGET"]))
        let hold = ReceiptHold.duration(from: environment["MOOT_RECEIPT_HOLD_SECONDS"])

        let tokenizerAsset = try Self.asset(tokenizer, name: "tokenizer.json")
        let assets = try Self.files(in: asset).map {
            try Self.asset($0, name: "model/" + String($0.path.dropFirst(asset.path.count + 1)))
        } + [tokenizerAsset, try Self.asset(budget, name: "cl100k_base.tiktoken")]
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        func descriptor(packageID: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: packageID, checkpointRevision: "col-small-live", assets: assets,
                tokenizerHash: tokenizerAsset.sha256, architecture: "llmlingua2-mbert-coreai", precision: "fp16",
                backendABI: "coreai-llmlingua2-token-scores-v2", adapterVersion: "microsoft-protected-v2",
                supportedTaskKinds: ["token-scoring", "structured-generation"], languages: ["multilingual"],
                inputLimit: 16_384, outputLimit: 512, installedBytes: installed, estimatedPeakBytes: installed)
        }
        // Options nil: the load asks for the fp16 form's own preference, the Neural Engine.
        let backend = try await LLMLinguaCoreAIBackendFactory(modelURL: asset, tokenizerURL: tokenizer)
            .load(descriptor: descriptor(packageID: try descriptor(packageID: "").derivedPackageID()))
        func scores(_ ids: [Int]) async throws -> [Double] {
            let output = try await backend.generate(StructuredGenerationRequest(requestID: UUID(),
                renderedInput: try JSONSerialization.data(withJSONObject: ["ids": ids]),
                maximumOutputTokens: 512, deadline: .distantFuture))
            let decoded = try #require(try JSONSerialization.jsonObject(with: output.bytes) as? [String: [Double]])
            return try #require(decoded["scores"])
        }

        for (text, record) in Self.records.enumerated() {
            let scored = try await scores(record.ids)
            // Printed before the expectations so the lab reads the numbers even when one fails.
            let line = try JSONSerialization.data(withJSONObject: ["port": "swift", "text": text, "scores": scored],
                                                  options: [.sortedKeys])
            print("COL_SMALL_LIVE " + String(decoding: line, as: UTF8.self))
            #expect(scored.count == record.ids.count, "text \(text)")
            #expect(scored.allSatisfy { $0.isFinite && $0 >= 0 && $0 <= 1 }, "text \(text)")
            #expect(Set(scored.indices.filter { scored[$0] > 0.5 }) == record.kept, "text \(text)")
        }
        if let hold {
            let clock = ContinuousClock()
            let end = clock.now.advanced(by: hold)
            while clock.now < end { _ = try await scores(Self.records[0].ids) }
        }
        await backend.unload()
    }

    /// Every regular file under the asset directory (the enumerator cannot be iterated from async code).
    private static func files(in root: URL) throws -> [URL] {
        guard let enumerator = FileManager.default.enumerator(at: root, includingPropertiesForKeys: [.isRegularFileKey]) else {
            throw RuntimeFailure.assetMismatch
        }
        var files: [URL] = []
        for case let file as URL in enumerator where try file.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true {
            files.append(file)
        }
        return files
    }

    /// Hashes `url` in 1 MiB reads, each drained by its own autorelease pool, so the lab's
    /// footprint figure for this process never holds a whole asset in memory.
    private static func asset(_ url: URL, name: String) throws -> ModelAsset {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        var hash = SHA256(); var count: Int64 = 0
        var finished = false
        while !finished {
            try autoreleasepool {
                guard let chunk = try handle.read(upToCount: 1 << 20), !chunk.isEmpty else { finished = true; return }
                count += Int64(chunk.count); hash.update(data: chunk)
            }
        }
        return ModelAsset(name: name, path: url.path,
            sha256: hash.finalize().map { String(format: "%02x", $0) }.joined(), bytes: count)
    }
}
#endif
