#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders

actor CoreAILatticeWindowScorer: LatticeWindowScorer {
    private var model: AIModel?
    private var main: InferenceFunction?
    private let shape: LatticeClassifierShape
    private let form: LatticeWindowForm

    init(modelURL: URL, shape: LatticeClassifierShape, unit: ModelComputeUnit, load: LatticeModelLoad) async throws {
        self.shape = shape
        let loaded = try await load(modelURL, unit, LatticeClassifierGraph.loadLabel)
        form = try LatticeWindowForm(inputs: CoreAIFunctionDescriber.inputs(of: loaded.main),
                                     outputs: CoreAIFunctionDescriber.outputs(of: loaded.main), shape: shape)
        main = loaded.main
        model = loaded.model
    }

    func logits(for window: LatticeClassifierWindow) async throws -> [Float] {
        guard let main else { throw RuntimeFailure.unavailableBackend }
        let inputs = try LatticeWindowInputs(window: window, shape: shape).graphInputs(shape: shape)
        await LatticeExecutionGate.shared.acquire()
        defer { LatticeExecutionGate.shared.release() }
        var result = try await main.run(inputs: inputs)
        guard let logits = result.remove("logits")?.ndArray else { throw RuntimeFailure.inferenceFailed }
        return try form.rows(of: logits, used: window.labelSpans.count)
    }

    func unload() async { main = nil; model = nil }
}
#endif
