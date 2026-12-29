#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKit

actor CompileAheadCalls {
    private var calls: [(String, ModelComputeUnit)] = []
    func append(_ model: String, _ unit: ModelComputeUnit) { calls.append((model, unit)) }
    func recorded() -> [(String, ModelComputeUnit)] { calls }
}
#endif
