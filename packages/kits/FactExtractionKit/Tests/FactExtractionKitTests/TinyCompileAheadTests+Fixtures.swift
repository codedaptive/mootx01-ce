#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit
@testable import FactExtractionKitProviders

extension TinyCompileAheadTests {
    final class Log<Item: Sendable>: @unchecked Sendable {
        private let lock = NSLock()
        private var items: [Item] = []
        var all: [Item] { lock.withLock { items } }
        func add(_ item: Item) { lock.withLock { items.append(item) } }
    }

    struct Compiled: Equatable { let model: String; let unit: ModelComputeUnit; let compiles: [ModelUnitCompile] }

    struct Boom: Error {}

    static let spec = FactExtractorModelSpec(providerID: "scripted", modelID: "m", modelVersion: "v",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel, maximumInputCharacters: 100,
        maximumFactsPerSource: 4)

    static func ahead(_ queue: ModelCompileAheadQueue, _ claim: CoreAITinyLoadClaim,
                      _ pins: Log<ModelComputeUnit?>) throws -> TinyCompileAhead {
        TinyCompileAhead(configuration: try CoreAINuExtractWorkerConfiguration(
            assetURL: URL(fileURLWithPath: "/tiny.aimodel"), tokenizerURL: URL(fileURLWithPath: "/tokenizer.json"),
            modelVersion: "v", prefillTokens: 64), queue: queue, claim: claim) { config, _ in
            pins.add(ModelCompileAhead.pinnedUnit)
            return CoreAINuExtractRuntime(spec: config.spec, generate: { _, _ in "" })
        }
    }
}
#endif
