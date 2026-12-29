#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders

final class ResidentTinySteps<Base: ResidentBase>: TinyKeyValueSteps
where Base.StepInputs == [String: NDArray], Base.StepStates == [String: NDArray], Base.StepOutputs: ResidentStepLogits {
    private let base: Base
    private var states: [String: NDArray] = [:]
    var request: LoRAAdapterBoundRequest?
    var adapter: ResidentAdapterChoice = .zero
    var capacity: Int { base.stepLayout.kvMax }
    var extendLength: Int? { base.stepLayout.extendChunkLength }
    var prefillTokens: Int { base.loadRecord.prefillInputLength }

    init(base: Base) {
        self.base = base
    }

    private(set) var stepFailed = false

    func resetStepFailure() {
        stepFailed = false
    }

    func prefill(_ tokens: [Int32]) async throws -> Int32 {
        let length = prefillTokens
        let inputs = tinyPrefillInputs(tokens: tokens, length: length)
        return try await run(.prefill, inputs: [
            "input_ids": NDArray(scalars: inputs.inputIDs, shape: [1, length]),
            "attention_mask": NDArray(scalars: inputs.mask, shape: [1, length]),
            "position": NDArray(scalars: [inputs.position], shape: [1]),
        ])
    }

    func step(_ token: Int32, at position: Int) async throws -> Int32 {
        try await run(.decode, inputs: [
            "input_ids": NDArray(scalars: [token], shape: [1, 1]),
            "attention_mask": NDArray(scalars: tinyStepMask(position: position, capacity: capacity), shape: [1, capacity]),
            "cache_pos": NDArray(scalars: [Int32(position)], shape: [1]),
        ])
    }

    func extend(_ tokens: [Int32], at start: Int) async throws -> Int32 {
        guard let length = extendLength else {
            stepFailed = true
            throw FactExtractionError.invalidRequest("NuExtract resident base has no extend step")
        }
        let inputs = tinyExtendInputs(tokens: tokens, start: start, length: length, capacity: capacity)
        return try await run(.extend, inputs: [
            "input_ids": NDArray(scalars: inputs.inputIDs, shape: [1, length]),
            "attention_mask": NDArray(scalars: inputs.mask, shape: [1, capacity]),
            "start": NDArray(scalars: [inputs.start], shape: [1]),
            "position": NDArray(scalars: [inputs.position], shape: [1]),
        ])
    }

    private func run(_ step: ResidentBaseStep, inputs: Base.StepInputs) async throws -> Int32 {
        guard let request else {
            stepFailed = true
            throw FactExtractionError.invalidRequest("NuExtract resident step has no adapter-bound request")
        }
        let outputs: Base.StepOutputs
        do {
            switch step {
            case .prefill:
                states = try base.freshStates()
                outputs = try await base.prefill(request, adapter: adapter, inputs: inputs, states: &states)
            case .decode:
                outputs = try await base.decode(request, adapter: adapter, inputs: inputs, states: &states)
            case .extend:
                outputs = try await base.extend(request, adapter: adapter, inputs: inputs, states: &states)
            }
        } catch {
            stepFailed = true
            switch error {
            case RuntimeFailure.deadlineExceeded:
                throw FactExtractionError.timedOut("shaped generation deadline elapsed")
            case let refusal as LoRARefusal:
                throw FactExtractionError.unavailable(refusal.description)
            default:
                throw FactExtractionError.inferenceFailed(String(describing: error))
            }
        }
        do {
            return try tinyArgmax(outputs.logits())
        } catch {
            stepFailed = true
            throw error
        }
    }
}
#endif
