import Foundation

/// The backend `MootAIWire.classifierAnswer` lends the classifier worker's
/// loop: its runs go through the host (`ModelHost.classify` and `generate`),
/// so a run's engine refusal reaches the host's `refusingPackageRun` typed and drops
/// the backend that ran there. The rest forwards to the host's loaded backend.
struct ModelHostRunBackend: ModelRuntimeBackend {
    let host: ModelHost
    let packageID: String
    let backend: any ModelRuntimeBackend

    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        try await host.classify(packageID: packageID, request)
    }

    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        try await host.generate(packageID: packageID, request)
    }

    func cancel(requestID: UUID) async { await backend.cancel(requestID: requestID) }

    func observedMemory(now: Date) async -> RuntimeMemorySample { await backend.observedMemory(now: now) }

    func unload() async { await backend.unload() }
}
