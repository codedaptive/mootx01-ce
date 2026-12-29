#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

extension CoreAIModelLoad {
    @TaskLocal public static var modelStandIn: (@Sendable (URL, ModelComputeUnit, String) async throws -> AIModel)?
}
#endif
