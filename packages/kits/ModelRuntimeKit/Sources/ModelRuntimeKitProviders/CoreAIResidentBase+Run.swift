#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit

extension CoreAIResidentBase {
    public func prefill(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                        inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs {
        try await run(.prefill, request: request, adapter: adapter, inputs: inputs, states: &states)
    }

    public func decode(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                       inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs {
        try await run(.decode, request: request, adapter: adapter, inputs: inputs, states: &states)
    }

    public func extend(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                       inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs {
        try await run(.extend, request: request, adapter: adapter, inputs: inputs, states: &states)
    }
}
#endif
