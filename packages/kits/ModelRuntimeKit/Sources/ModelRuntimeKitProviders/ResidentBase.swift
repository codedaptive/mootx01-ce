import ModelRuntimeKit

public protocol ResidentBase: Sendable {
    associatedtype StepInputs
    associatedtype StepStates: ~Copyable
    associatedtype StepOutputs: ~Copyable

    var baseManifest: LoRABaseManifest { get }
    var chargeBytes: Int64 { get }
    var loadRecord: ResidentBaseLoadRecord { get }
    var stepLayout: ResidentStepLayout { get }
    func freshStates() throws -> StepStates
    func adapter(for request: LoRAAdapterBoundRequest) async throws -> LoRAAdapter
    func prefill(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
    func decode(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
    func extend(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice,
                inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs
}
