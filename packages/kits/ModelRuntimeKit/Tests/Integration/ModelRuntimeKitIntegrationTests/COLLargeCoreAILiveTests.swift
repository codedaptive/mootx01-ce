#if os(macOS) && canImport(CoreAI)
import CryptoKit
import Foundation
import Testing
import ModelRuntimeKit
import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport

@Suite("COL large fp16 Core AI live check", .processQuiet(.shared),
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_LARGE_COREAI_ASSET"] != nil))
struct COLLargeCoreAILiveTests {
    private static let records: [(ids: [Int], kept: Set<Int>)] = [
        ([0, 25027, 109133, 47, 170249, 23, 11994, 387, 2357, 136, 26859, 4488, 99, 70, 60054, 5, 2],
         [1, 2, 4, 6, 7, 8, 10, 11, 14]),
        ([0, 581, 27734, 22, 587, 820, 15504, 7, 12638, 27734, 3934, 1632, 173, 18770, 100, 33938, 5, 2],
         [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
        ([0, 4865, 6777, 25027, 28288, 1672, 70, 799, 82451, 90125, 98, 103616, 32, 2],
         [3, 4, 7, 8, 9, 11, 13]),
    ]

    @Test func colLargeFp16ScoresTheRecordTexts() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: try #require(environment["MOOT_COL_LARGE_COREAI_ASSET"]), isDirectory: true)
        let tokenizer = URL(fileURLWithPath: try #require(environment["MOOT_COL_LARGE_TOKENIZER"]))
        let budget = URL(fileURLWithPath: try #require(environment["MOOT_COL_LARGE_BUDGET"]))
        let hold = ReceiptHold.duration(from: environment["MOOT_RECEIPT_HOLD_SECONDS"])

        let tokenizerAsset = try Self.asset(tokenizer, name: "tokenizer.json")
        let assets = try Self.files(in: asset).map {
            try Self.asset($0, name: "model/" + String($0.path.dropFirst(asset.path.count + 1)))
        } + [tokenizerAsset, try Self.asset(budget, name: "cl100k_base.tiktoken")]
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        func descriptor(packageID: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: packageID, checkpointRevision: "col-large-live", assets: assets,
                tokenizerHash: tokenizerAsset.sha256, architecture: "llmlingua2-xlmr-coreai", precision: "fp16",
                backendABI: "coreai-llmlingua2-token-scores-v2", adapterVersion: "microsoft-protected-v2",
                supportedTaskKinds: ["token-scoring", "structured-generation"], languages: ["multilingual"],
                inputLimit: 16_384, outputLimit: 512, installedBytes: installed, estimatedPeakBytes: installed)
        }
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
            let line = try JSONSerialization.data(withJSONObject: ["port": "swift", "text": text, "scores": scored],
                                                  options: [.sortedKeys])
            print("COL_LARGE_LIVE " + String(decoding: line, as: UTF8.self))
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
