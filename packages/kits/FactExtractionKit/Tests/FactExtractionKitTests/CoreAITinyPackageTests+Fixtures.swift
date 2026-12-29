@testable import FactExtractionKitProviders
import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Synchronization
import Testing

func tinyRoot() throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("tiny-package-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: root.appendingPathComponent("tiny.aimodel"), withIntermediateDirectories: true)
    return URL(fileURLWithPath: try #require(try root.resourceValues(forKeys: [.canonicalPathKey]).canonicalPath))
}

func tinyFixture(at root: URL,
                 receipt: String = #"{"schema_version":1,"precision":"q8","prefill_tokens":64,"measured_peak_bytes":4096}"#)
    throws -> [ModelAsset] {
    let weights = root.appendingPathComponent("tiny.aimodel/weights.bin")
    try Data("weights".utf8).write(to: weights)
    try Data(#"{"model":{"vocab":{"a":0},"merges":[]}}"#.utf8).write(to: root.appendingPathComponent("tokenizer.json"))
    try Data(receipt.utf8).write(to: root.appendingPathComponent("export-receipt.json"))
    return [try tinyAsset("model/weights.bin", weights),
            try tinyAsset("tokenizer.json", root.appendingPathComponent("tokenizer.json")),
            try tinyAsset("export-receipt.json", root.appendingPathComponent("export-receipt.json"))]
}

final class TinyLoadRecorder: Sendable {
    struct State {
        var loads = 0
        var inferences = 0
        var configuration: CoreAINuExtractWorkerConfiguration?
        var aroundLoadGiven = false
    }
    let state = Mutex(State())

    func load(_ configuration: CoreAINuExtractWorkerConfiguration, aroundLoadGiven: Bool) {
        state.withLock { $0.loads += 1; $0.configuration = configuration; $0.aroundLoadGiven = aroundLoadGiven }
    }

    func snapshot() -> State { state.withLock { $0 } }
}

struct TinyStandInExtractor: FactExtractor, NativeFactPromptGenerator {
    let recorder: TinyLoadRecorder
    let spec = FactExtractorModelSpec(providerID: "p", modelID: "m", modelVersion: "v", schemaVersion: "s",
        extractorKind: .specializedModel, maximumInputCharacters: 100, maximumFactsPerSource: 1)

    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        recorder.state.withLock { $0.inferences += 1 }
        throw FactExtractionError.unavailable("stand-in")
    }

    func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
        recorder.state.withLock { $0.inferences += 1 }
        return ""
    }
}

enum TinyPackageRefusal: Sendable {
    case architecture, taskKind, modelDeleted, unlistedFile, receiptTampered
}

enum ListedReceiptCase: Sendable {
    case intact, noPeak, unlisted, deleted, unreadable, changed, otherSchema, symlinked, directory
}

enum ListedReceiptOutcome: Sendable, Equatable {
    case read(prefillTokens: Int?, measuredPeakBytes: Int64?)
    case none
    case refused(RuntimeFailure)
}

#if os(macOS) && canImport(CoreAI)
typealias TinyLoad = @Sendable (CoreAINuExtractWorkerConfiguration, CoreAINuExtractInlineFactExtractor.AroundLoad?,
                                CoreAITinyLoadClaim) async throws -> any FactExtractor

func tinyStandInLoad(_ recorder: TinyLoadRecorder) -> TinyLoad {
    { configuration, aroundLoad, claim in
        try claim.claim()
        recorder.load(configuration, aroundLoadGiven: aroundLoad != nil)
        return TinyStandInExtractor(recorder: recorder)
    }
}

func tinyFailingLoad(_ recorder: TinyLoadRecorder) -> TinyLoad {
    { configuration, aroundLoad, claim in
        try claim.claim()
        recorder.load(configuration, aroundLoadGiven: aroundLoad != nil)
        claim.release()
        throw FactExtractionError.unavailable("x")
    }
}
#endif
