import Foundation

public protocol ModelRuntimeBackend: Sendable {
    /// Classifies `request` with the loaded model. Calls through `ModelRuntimeManager`
    /// are serialized per package and validated as `classify(request:session:)` describes.
    /// Through the manager, a thrown `RuntimeFailure` is rethrown unchanged; a
    /// `ModelEngineRefusal` becomes `resourceDenied`; any other backend error becomes
    /// `inferenceFailed`.
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification
    /// Generates from `request.renderedInput` within `request.maximumOutputTokens`. Calls
    /// through `ModelRuntimeManager` validate input length and returned token counts as
    /// `generate(request:session:)` describes. Through the manager, a thrown `RuntimeFailure`
    /// is rethrown unchanged; a `ModelEngineRefusal` becomes `resourceDenied`; any other
    /// backend error becomes `inferenceFailed`.
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration
    /// Asks the backend to stop work for `requestID`; preemption is not guaranteed. The
    /// manager's `cancel(requestID:)` awaits this for a running request; `release(reservation:)`
    /// invokes it for running requests in unawaited, unstructured tasks. The manager discards
    /// successfully returned output from cancelled requests; backend failures follow its error mapping.
    func cancel(requestID: UUID) async
    /// Reports the backend's memory at `now`. `status(now:)` awaits this only for a loaded
    /// backend with no call running. The sampler must return promptly and never wait on inference.
    /// A sample with both counts nil makes the backend unobserved; a nil count means not measured,
    /// and a negative count is summed as zero.
    func observedMemory(now: Date) async -> RuntimeMemorySample
    /// Releases the backend's resources. The manager calls it from `reserve(request:)` for
    /// idle victims, `releaseIdle(now:)`, `unloadIfIdle(packageID:)`,
    /// `session(packageID:reservation:)` when the post-load asset check fails, and after a
    /// `classify` or `generate` run the engine refused, and drops its loaded entry only after
    /// this returns.
    func unload() async
}
