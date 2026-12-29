#if os(macOS) && canImport(CoreAI)
import CryptoKit
import Darwin
import Foundation
import Testing
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

/// Opt-in measurement of an installed LLMLingua-2 Core AI package through the
/// product backend: process footprint before load, after load and after the
/// timed windows, milliseconds per 512-token window, and the pid, so a stack
/// sample taken during the hold proves where the graph ran
/// (`ANERegionCallOpHandler` for the Neural Engine).
///
///   MOOTX01_LLMLINGUA_ASSET      the .aimodel directory
///   MOOTX01_LLMLINGUA_PRECISION  "fp16" (Neural Engine split) or "w8a16" (GPU single graph)
///   MOOTX01_LLMLINGUA_XLM        "1" for the XLM-R package; mBERT otherwise
///   MOOTX01_LLMLINGUA_TOKENIZER  tokenizer.json; MOOTX01_LLMLINGUA_BUDGET  cl100k_base.tiktoken
///   MOOTX01_LLMLINGUA_HOLD       seconds to keep running windows after the timing, for `sample` (default 0)
///   MOOTX01_LLMLINGUA_REPORT     optional file that receives the figures (with the pid) before the hold
///
/// The process footprint does not include memory the Neural Engine service
/// holds for a compiled program, so a memory figure for the fp16 package also
/// needs the system service's footprint around the load.
@Suite("LLMLingua Core AI live measurement",
       .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_LLMLINGUA_ASSET"] != nil))
struct LLMLinguaCoreAILiveTests {
    // slow: This opt-in measurement loads a Core AI LLMLingua package and times 50 full windows through the product backend.
    @Test func measuresThroughTheProductBackend() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: try #require(environment["MOOTX01_LLMLINGUA_ASSET"]), isDirectory: true)
        let tokenizer = URL(fileURLWithPath: try #require(environment["MOOTX01_LLMLINGUA_TOKENIZER"]))
        let budget = URL(fileURLWithPath: try #require(environment["MOOTX01_LLMLINGUA_BUDGET"]))
        let precision = try #require(environment["MOOTX01_LLMLINGUA_PRECISION"])
        let isXLM = environment["MOOTX01_LLMLINGUA_XLM"] == "1"
        let hold = Double(environment["MOOTX01_LLMLINGUA_HOLD"] ?? "0") ?? 0

        var assets = try Self.files(in: asset).map {
            try Self.asset($0, name: "model/" + String($0.path.dropFirst(asset.path.count + 1)))
        }
        assets.append(try Self.asset(tokenizer, name: "tokenizer.json"))
        assets.append(try Self.asset(budget, name: "cl100k_base.tiktoken"))
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: "live-measurement", assets: assets,
            tokenizerHash: assets.first { $0.name == "tokenizer.json" }!.sha256,
            architecture: isXLM ? "llmlingua2-xlmr-coreai" : "llmlingua2-mbert-coreai", precision: precision,
            backendABI: "coreai-llmlingua2-token-scores-v2", adapterVersion: "microsoft-protected-v2",
            supportedTaskKinds: ["token-scoring", "structured-generation"], languages: ["multilingual"],
            inputLimit: 16_384, outputLimit: 512, installedBytes: installed, estimatedPeakBytes: installed)
        let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)

        let before = Self.footprint()
        let backend = try await LLMLinguaCoreAIBackendFactory(modelURL: asset, tokenizerURL: tokenizer)
            .load(descriptor: descriptor)
        let loaded = Self.footprint()
        let body = (0..<510).map { 1_000 + ($0 * 37) % 90_000 }
        let ids = isXLM ? [0] + body + [2] : [101] + body + [102]
        let input = try JSONSerialization.data(withJSONObject: ["ids": ids])
        func window() async throws -> [Double] {
            let output = try await backend.generate(StructuredGenerationRequest(requestID: UUID(),
                renderedInput: input, maximumOutputTokens: 512, deadline: .distantFuture))
            let decoded = try #require(try JSONSerialization.jsonObject(with: output.bytes) as? [String: [Double]])
            return try #require(decoded["scores"])
        }
        let first = try await window()
        #expect(first.count == 512)
        #expect(first.allSatisfy { $0.isFinite && $0 >= 0 && $0 <= 1 })
        let clock = ContinuousClock()
        let runs = 50
        let elapsed = try await clock.measure { for _ in 0..<runs { _ = try await window() } }
        let after = Self.footprint()
        let milliseconds = Double(elapsed.components.seconds) * 1_000
            + Double(elapsed.components.attoseconds) / 1e15
        let figures = try JSONSerialization.data(withJSONObject: [
            "pid": Int(getpid()), "precision": precision, "xlm": isXLM,
            "footprint_mb_before": before, "footprint_mb_loaded": loaded, "footprint_mb_after": after,
            "ms_per_window": (milliseconds / Double(runs) * 100).rounded() / 100], options: [.sortedKeys])
        print("LLMLINGUA_LIVE " + String(decoding: figures, as: UTF8.self))
        // The test runner relays stdout only when the process ends, so a sampler waiting on the
        // pid reads it from this file, written before the hold starts.
        if let report = environment["MOOTX01_LLMLINGUA_REPORT"] {
            try figures.write(to: URL(fileURLWithPath: report))
        }
        if hold > 0 {
            let end = clock.now.advanced(by: .seconds(hold))
            while clock.now < end { _ = try await window() }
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

    private static func asset(_ url: URL, name: String) throws -> ModelAsset {
        let handle = try FileHandle(forReadingFrom: url)
        defer { try? handle.close() }
        var hash = SHA256(); var count: Int64 = 0
        // Each iteration reads at most 1 MiB inside its own autorelease pool, which drains that
        // read's autoreleased bytes before the next read.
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

    /// Process physical footprint in MB, the figure Activity Monitor and `footprint` report.
    private static func footprint() -> Int {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let status = withUnsafeMutablePointer(to: &info) { pointer in
            pointer.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return status == KERN_SUCCESS ? Int(info.phys_footprint / 1_048_576) : -1
    }
}
#endif
