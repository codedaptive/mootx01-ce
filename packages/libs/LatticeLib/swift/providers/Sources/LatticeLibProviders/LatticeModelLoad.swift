#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

public typealias LatticeModelLoad = @Sendable (_ url: URL, _ preferring: ModelComputeUnit, _ name: String) async throws
    -> (model: AIModel, main: InferenceFunction)
#endif
