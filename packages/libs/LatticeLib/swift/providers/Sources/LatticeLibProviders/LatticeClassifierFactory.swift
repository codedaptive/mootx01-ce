#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

public struct LatticeClassifierFactory: ModelRuntimeBackendFactory {
    public let modelURL: URL
    public let tokenizerURL: URL
    public let computeUnit: ModelComputeUnit?
    private let load: LatticeModelLoad
    public init(modelURL: URL, tokenizerURL: URL, computeUnit: ModelComputeUnit? = nil, load: @escaping LatticeModelLoad) {
        self.modelURL = modelURL; self.tokenizerURL = tokenizerURL; self.computeUnit = computeUnit; self.load = load
    }

    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard descriptor.supportedTaskKinds.contains("classification"),
              let preferredUnit = LatticeClassifierGraph.preferredUnit(for: descriptor.architecture) else {
            throw RuntimeFailure.unsupportedPackage
        }
        do {
            try descriptor.validateAssetCoverage(roots: [modelURL, tokenizerURL])
        } catch let failure as RuntimeFailure {
            throw failure
        } catch {
            throw RuntimeFailure.assetMismatch
        }
        return LatticeClassifierBackend(encoder: try LatticePromptEncoder(tokenizerURL: tokenizerURL), shape: .pinned,
            scorer: try await CoreAILatticeWindowScorer(modelURL: modelURL, shape: .pinned,
                unit: computeUnit ?? preferredUnit, load: load))
    }
}
#endif
