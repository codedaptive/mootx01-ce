import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// Supplies the existing native Tiny extractor to the shared runtime. No model
/// or tokenizer is built at metadata-registration time.
public struct NuExtractRuntimeBackendFactory: ModelRuntimeBackendFactory {
    private let makeExtractor: @Sendable (ModelPackageDescriptor) async throws -> any FactExtractor
    private let unloadExtractor: @Sendable (any FactExtractor) async -> Void
    private let measureExtractor: @Sendable (any FactExtractor, Date) async -> RuntimeMemorySample

    /// Creates the factory. `observedMemory` samples the loaded extractor's memory.
    /// - Parameter observedMemory: Samples the extractor's memory. The closure returns
    ///   promptly and never awaits inference or the child's lifecycle. It always returns
    ///   a `RuntimeMemorySample`; that sample's byte counts (`residentBytes`,
    ///   `workerBytes`) are nil when the sample cannot be taken without waiting or the
    ///   bytes are unavailable.
    public init(makeExtractor: @escaping @Sendable (ModelPackageDescriptor) async throws -> any FactExtractor,
                unload: @escaping @Sendable (any FactExtractor) async -> Void,
                observedMemory: @escaping @Sendable (any FactExtractor, Date) async -> RuntimeMemorySample) {
        self.makeExtractor = makeExtractor; self.unloadExtractor = unload
        self.measureExtractor = observedMemory
    }
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        guard descriptor.supportedTaskKinds.contains("structured-generation") else {
            throw RuntimeFailure.unsupportedPackage
        }
        let extractor = try await makeExtractor(descriptor)
        return NuExtractRuntimeBackend(extractor: extractor, descriptor: descriptor, unload: unloadExtractor,
                                       measure: measureExtractor)
    }
}

private actor NuExtractRuntimeBackend: ModelRuntimeBackend {
    private let extractor: any FactExtractor
    private let descriptor: ModelPackageDescriptor
    private let unloading: @Sendable (any FactExtractor) async -> Void
    private let measuring: @Sendable (any FactExtractor, Date) async -> RuntimeMemorySample
    private var requests: [UUID: Task<Data, Error>] = [:]
    /// The extractor's load count when its files were last verified.
    private var verifiedGeneration: UInt64 = 0
    /// The refusal the check after a load found; every later request throws it.
    private var refusal: RuntimeFailure?
    init(extractor: any FactExtractor, descriptor: ModelPackageDescriptor,
         unload: @escaping @Sendable (any FactExtractor) async -> Void,
         measure: @escaping @Sendable (any FactExtractor, Date) async -> RuntimeMemorySample) {
        self.extractor = extractor; self.descriptor = descriptor; unloading = unload; measuring = measure
    }

    /// After the extractor reports a new model load, including a load in the
    /// mootai child, verify the descriptor's identity and the package's files:
    /// the manager checked them before its load, and this is the
    /// check after the model actually read them. An invalid identity is refused
    /// as `unsupportedPackage`, a file difference as `assetMismatch`. Either one
    /// unloads the extractor and fails this and every later request the same way.
    private func verifyAfterLoad() async throws {
        guard let counting = extractor as? any RuntimeLoadCounting else { return }
        let generation = await counting.loadGeneration()
        guard generation != verifiedGeneration else { return }
        do { try descriptor.validateAssets() } catch {
            // Any error but the identity refusal is assetMismatch, including a JSON
            // error from deriving the package ID, so both ports report the same set.
            // Rust twin: verify_after_load in
            // rust-providers/src/runtime_fact_extractor/nu_extract_runtime_backend.rs.
            let failure: RuntimeFailure = (error as? RuntimeFailure) == .unsupportedPackage
                ? .unsupportedPackage : .assetMismatch
            refusal = failure
            await unloading(extractor)
            throw failure
        }
        verifiedGeneration = generation
    }
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.unsupportedPackage
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        if let refusal { throw refusal }
        let task = Task<Data, Error> {
            if let shaped = try? JSONDecoder().decode(RuntimeFactPrompt.self, from: request.renderedInput) {
                guard let native = extractor as? any NativeFactPromptGenerator else {
                    throw RuntimeFailure.unsupportedPackage
                }
                let raw = try await native.generatePrompt(shaped.prompt, budget: shaped.budget)
                return try JSONEncoder().encode(RuntimeFactPromptOutput(rawOutput: raw))
            }
            let extraction = try JSONDecoder().decode(FactExtractionRequest.self, from: request.renderedInput)
            let raw = try await extractor.extract(extraction)
            let response: FactExtractionResponse
            if extractor.spec.providerID == "apple-coreai-nuextract-inline",
               raw.providerID == "apple-coreai-nuextract-worker",
               raw.modelID == extractor.spec.modelID,
               raw.modelVersion == extractor.spec.modelVersion,
               raw.schemaVersion == extractor.spec.schemaVersion {
                response = FactExtractionResponse(sourceDigest: raw.sourceDigest,
                    providerID: extractor.spec.providerID, modelID: raw.modelID,
                    modelVersion: raw.modelVersion, schemaVersion: raw.schemaVersion,
                    candidates: raw.candidates)
            } else { response = raw }
            return try JSONEncoder().encode(response)
        }
        requests[request.requestID] = task
        defer { requests[request.requestID] = nil }
        do {
            let bytes = try await task.value
            try await verifyAfterLoad()
            return RuntimeGeneration(bytes: bytes, stopReason: "complete", inputTokens: nil, outputTokens: nil)
        } catch let error as FactExtractionError {
            switch error {
            case .needsSubdivision: throw RuntimeFailure.requestLimitExceeded
            case .malformedResponse: throw RuntimeFailure.malformedOutput
            case .timedOut: throw RuntimeFailure.deadlineExceeded
            // An unavailable engine or mootai child is an unavailable backend,
            // not a failed inference. Swift's tests use an actor with no engine;
            // Rust's use a mootai child that cannot start. Both map to
            // unavailableBackend. Rust twins in mootai_host_tests,
            // rust-providers/src/runtime_fact_extractor_mootai_tests.rs:
            // an_unavailable_mootai_host_is_unavailable_for_a_raw_template_request and
            // an_unavailable_mootai_host_is_unavailable_for_an_extraction_request.
            case .unavailable: throw RuntimeFailure.unavailableBackend
            // The Tiny client's cancel (SPEC § The Tiny extractor over the child);
            // exact text, so another inference failure stays one. Rust's
            // nu_extract_runtime_backend.rs maps the same text for both requests.
            case .inferenceFailed("mootai request cancelled"): throw RuntimeFailure.cancelled
            default: throw RuntimeFailure.inferenceFailed
            }
        } catch {
            #if os(macOS)
            // The mootai child refusing a start because its previous child is
            // unreaped (S-196) is an unavailable backend, like `.unavailable`
            // above: the work stays queued, not a failed inference. The Tiny
            // client already maps it to `.unavailable`; this arm is for an
            // extractor that lets the child's own error through.
            if error is MootAIFailure { throw RuntimeFailure.unavailableBackend }
            #endif
            throw error
        }
    }
    func cancel(requestID: UUID) async { requests[requestID]?.cancel() }
    func observedMemory(now: Date) async -> RuntimeMemorySample { await measuring(extractor, now) }
    func unload() async { await unloading(extractor) }
}
