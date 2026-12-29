import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import ModelRuntimeKit

/// `RuntimeFactExtractor.generatePrompt` maps a worker reply whose raw-output
/// envelope does not decode to `malformedResponse`, as Rust's `generate_prompt`
/// does, so the per-entry extractor fails the source on it in both ports. A
/// `resourceDenied` (an engine refusal, or a request the budget cannot admit)
/// maps to `unavailable` for both requests.
@Suite struct RuntimeFactExtractorEnvelopeTests {
    /// A backend whose every generation answers `bytes`.
    struct Answering: ModelRuntimeBackend, ModelRuntimeBackendFactory {
        let bytes: Data
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { self }
        func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
        func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
            RuntimeGeneration(bytes: bytes, stopReason: "complete", inputTokens: nil, outputTokens: nil)
        }
        func cancel(requestID: UUID) async {}
        func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
        func unload() async {}
    }

    static func extractor(answering bytes: Data, factory: (any ModelRuntimeBackendFactory)? = nil,
                          limitBytes: Int64 = 1 << 30) throws -> RuntimeFactExtractor {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("envelope-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let weights = Data("weights".utf8), url = directory.appendingPathComponent("model.bin")
        try weights.write(to: url)
        let digest = SHA256.hash(data: weights).map { String(format: "%02x", $0) }.joined()
        let asset = ModelAsset(name: "model.bin", path: url.path, sha256: digest, bytes: Int64(weights.count))
        let provisional = ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: [asset], tokenizerHash: "",
            architecture: "stub", precision: "fp32", backendABI: "stub-v1", adapterVersion: "1",
            supportedTaskKinds: ["structured-generation"], languages: ["en"], inputLimit: 65_536, outputLimit: 1_024,
            installedBytes: asset.bytes, estimatedPeakBytes: 1_024)
        let descriptor = ModelPackageDescriptor(packageID: try provisional.derivedPackageID(), checkpointRevision: "r1",
            assets: [asset], tokenizerHash: "", architecture: "stub", precision: "fp32", backendABI: "stub-v1",
            adapterVersion: "1", supportedTaskKinds: ["structured-generation"], languages: ["en"], inputLimit: 65_536,
            outputLimit: 1_024, installedBytes: asset.bytes, estimatedPeakBytes: 1_024)
        let manager = ModelRuntimeManager(limitBytes: limitBytes, hostPolicy: .inline, factory: factory ?? Answering(bytes: bytes))
        return RuntimeFactExtractor(spec: .init(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
            extractorKind: .specializedModel, maximumInputCharacters: 10_000, maximumFactsPerSource: 8),
            manager: manager, descriptor: descriptor, ownerID: "owner")
    }

    static let budget = FactWorkBudget(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 8)

    /// Load and run refusals leave both kinds of work unavailable, so they stay queued.
    /// Rust twin: map_error_tests::an_engine_refusal_is_unavailable.
    @Test("An engine refusal (resourceDenied) is unavailable for prompt and extraction requests", arguments: [true, false])
    func anEngineRefusalIsUnavailable(refusesLoad: Bool) async throws {
        let extractor = try Self.extractor(answering: Data(), factory: FailingRuntimeBackend(failure: .resourceDenied, failsLoad: refusesLoad))
        await #expect(throws: FactExtractionError.unavailable("runtime capacity denied")) {
            _ = try await extractor.generatePrompt("prompt", budget: Self.budget)
        }
        await #expect(throws: FactExtractionError.unavailable("runtime capacity denied")) {
            _ = try await extractor.extract(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
                sourceText: "text", eligibleSourceSpans: [], maximumFacts: 4))
        }
    }

    /// Reserve refuses the 1,024-byte package with no idle victim under a 512-byte budget.
    /// Rust twin: map_error_tests::a_request_the_budget_cannot_admit_is_unavailable.
    @Test("A request the process budget cannot admit (resourceDenied) is unavailable for prompt and extraction requests",
          arguments: ["prompt", "extraction"])
    func aRequestTheBudgetCannotAdmitIsUnavailable(request: String) async throws {
        let extractor = try Self.extractor(answering: Data(), limitBytes: 512)
        if request == "prompt" {
            await #expect(throws: FactExtractionError.unavailable("runtime capacity denied")) {
                _ = try await extractor.generatePrompt("prompt", budget: Self.budget)
            }
        } else {
            await #expect(throws: FactExtractionError.unavailable("runtime capacity denied")) {
                _ = try await extractor.extract(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
                    sourceText: "text", eligibleSourceSpans: [], maximumFacts: 4))
            }
        }
    }

    /// A backend that keeps the last rendered input it was asked to generate.
    final class Capturing: ModelRuntimeBackend, ModelRuntimeBackendFactory, @unchecked Sendable {
        private let lock = NSLock()
        private var input: Data?
        var rendered: Data? { lock.withLock { input } }
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { self }
        func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
        func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
            lock.withLock { input = request.renderedInput }
            return RuntimeGeneration(bytes: Data(#"{"rawOutput":"{}"}"#.utf8), stopReason: "complete", inputTokens: nil, outputTokens: nil)
        }
        func cancel(requestID: UUID) async {}
        func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
        func unload() async {}
    }

    /// The request's deadline (60 s plus 100 ms per output token when the
    /// budget states none) travels in the rendered input's budget, so the
    /// engine and its worker client see it; without it the client's flat 60 s
    /// watchdog would kill a generation to the output cap.
    @Test("The request's deadline travels to the engine in the rendered input")
    func theRequestDeadlineTravelsToTheEngine() async throws {
        let capturing = Capturing()
        let extractor = try Self.extractor(answering: Data(), factory: capturing)
        let before = Date().timeIntervalSince1970 * 1000
        _ = try await extractor.generatePrompt("prompt", budget: Self.budget)
        let rendered = try #require(capturing.rendered)
        let object = try #require(try JSONSerialization.jsonObject(with: rendered) as? [String: Any])
        let deadline = try #require((object["budget"] as? [String: Any])?["deadlineUnixMilliseconds"] as? Double)
        #expect(deadline >= before + 162_400 - 1 && deadline <= Date().timeIntervalSince1970 * 1000 + 162_400)
    }

    @Test("A decodable envelope returns its raw output")
    func aDecodableEnvelopeReturnsItsRawOutput() async throws {
        let extractor = try Self.extractor(answering: Data(#"{"rawOutput":"{\"age\":[]}"}"#.utf8))
        #expect(try await extractor.generatePrompt("prompt", budget: Self.budget) == #"{"age":[]}"#)
    }

    @Test("An envelope that does not decode is a malformed response")
    func anUndecodableEnvelopeIsAMalformedResponse() async throws {
        let extractor = try Self.extractor(answering: Data("not an envelope".utf8))
        await #expect(throws: FactExtractionError.malformedResponse("native worker returned an undecodable raw output envelope")) {
            _ = try await extractor.generatePrompt("prompt", budget: Self.budget)
        }
    }

    /// The backend `NuExtractRuntimeBackendFactory` returns over a NuExtract
    /// engine actor that holds no engine. Its `init(spec:run:)` carries no native
    /// configuration, so a raw-template request reaches the actor's `runtime()`
    /// guard (`FactExtractionError.unavailable`). An extraction request reaches
    /// the actor's `run` seam, which this helper makes throw the same error the
    /// actor throws when it has no engine.
    static func unloadedInlineBackend() async throws -> any ModelRuntimeBackend {
        let spec = FactExtractorModelSpec(providerID: "apple-coreai-nuextract-inline", modelID: "numind/NuExtract-1.5-tiny",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 12_000, maximumFactsPerSource: 16)
        let descriptor = ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: [], tokenizerHash: "",
            architecture: "nuextract-candle-tiny", precision: "gguf-q4_0", backendABI: "nuextract-worker-v3",
            adapterVersion: "test", supportedTaskKinds: ["structured-generation"], languages: ["en"],
            inputLimit: 1_024, outputLimit: 64, installedBytes: 0, estimatedPeakBytes: 1)
        let factory = NuExtractRuntimeBackendFactory(
            makeExtractor: { _ in
                CoreAINuExtractInlineFactExtractor(spec: spec) { _ in
                    throw FactExtractionError.unavailable("NuExtract engine is unavailable")
                }
            },
            unload: { _ in },
            observedMemory: { _, now in .init(residentBytes: nil, workerBytes: nil, sampledAt: now) })
        return try await factory.load(descriptor: descriptor)
    }

    /// Swift's engine actor with no engine and Rust's mootai child that cannot
    /// start both map to unavailableBackend for raw-template requests.
    /// Rust twin: `mootai_host_tests::an_unavailable_mootai_host_is_unavailable_for_a_raw_template_request`
    /// in `rust-providers/src/runtime_fact_extractor_mootai_tests.rs`.
    @Test("An unavailable mootai host is unavailable for a raw-template request")
    func anUnavailableMootAIHostIsUnavailableForARawTemplateRequest() async throws {
        /// Mirrors the shape `RuntimeFactExtractor.generatePrompt` renders for a raw template.
        struct RawTemplateBody: Encodable { let prompt: String; let budget: FactWorkBudget }
        let backend = try await Self.unloadedInlineBackend()
        let body = try JSONEncoder().encode(RawTemplateBody(prompt: "p", budget: Self.budget))
        let request = StructuredGenerationRequest(requestID: UUID(), renderedInput: body,
            maximumOutputTokens: 64, deadline: Date().addingTimeInterval(60))
        await #expect(throws: RuntimeFailure.unavailableBackend) {
            _ = try await backend.generate(request)
        }
    }

#if os(macOS)
    /// A native extractor standing in for the mootai client of an extractor that lets
    /// the child's own `MootAIFailure` through: its every request is refused as the
    /// child refuses a start while its previous child is unreaped (S-196).
    private struct RefusedByUnreapedChild: FactExtractor, NativeFactPromptGenerator {
        let spec = FactExtractorModelSpec(providerID: "p", modelID: "m", modelVersion: "v", schemaVersion: "s",
            extractorKind: .specializedModel, maximumInputCharacters: 100, maximumFactsPerSource: 1)
        static let refusal = MootAIFailure.previousChildNotExited(processID: 4242, waitedSeconds: 5)
        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse { throw Self.refusal }
        func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String { throw Self.refusal }
    }

    /// The mootai child refusing a start because its previous child is unreaped
    /// (`MootAIFailure`) is an unavailable backend for a raw-template request and for
    /// an extraction request, so the work stays queued rather than failing as an
    /// inference. Rust's twin of the mapping is `MootAIFailure::runtime_failure`.
    @Test("A start refused by an unreaped previous mootai child is unavailable for raw-template and extraction requests")
    func aStartRefusedByAnUnreapedChildIsUnavailable() async throws {
        struct RawTemplateBody: Encodable { let prompt: String; let budget: FactWorkBudget }
        let descriptor = ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: [], tokenizerHash: "",
            architecture: "nuextract-coreai-tiny", precision: "q8", backendABI: "coreai-nuextract-v3",
            adapterVersion: "test", supportedTaskKinds: ["structured-generation"], languages: ["en"],
            inputLimit: 1_024, outputLimit: 64, installedBytes: 0, estimatedPeakBytes: 1)
        let factory = NuExtractRuntimeBackendFactory(makeExtractor: { _ in RefusedByUnreapedChild() },
            unload: { _ in },
            observedMemory: { _, now in .init(residentBytes: nil, workerBytes: nil, sampledAt: now) })
        let backend = try await factory.load(descriptor: descriptor)
        let raw = StructuredGenerationRequest(requestID: UUID(),
            renderedInput: try JSONEncoder().encode(RawTemplateBody(prompt: "p", budget: Self.budget)),
            maximumOutputTokens: 64, deadline: Date().addingTimeInterval(60))
        await #expect(throws: RuntimeFailure.unavailableBackend) { _ = try await backend.generate(raw) }
        let extraction = StructuredGenerationRequest(requestID: UUID(),
            renderedInput: try JSONEncoder().encode(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
                sourceText: "text", eligibleSourceSpans: [], maximumFacts: 4)),
            maximumOutputTokens: 64, deadline: Date().addingTimeInterval(60))
        await #expect(throws: RuntimeFailure.unavailableBackend) { _ = try await backend.generate(extraction) }
    }
#endif

    /// A native extractor standing in for the Tiny client whose every request was cancelled.
    private struct CancelledTiny: FactExtractor, NativeFactPromptGenerator {
        let spec = FactExtractorModelSpec(providerID: "p", modelID: "m", modelVersion: "v", schemaVersion: "s",
            extractorKind: .specializedModel, maximumInputCharacters: 100, maximumFactsPerSource: 1)
        static let cancel = FactExtractionError.inferenceFailed("mootai request cancelled")
        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse { throw Self.cancel }
        func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String { throw Self.cancel }
    }

    /// The Tiny client's cancel reaches the runtime as `RuntimeFailure.cancelled` for a
    /// raw-template request and for an extraction request (SPEC § The Tiny extractor
    /// over the child). Rust twin: the ZIT `tiny_extraction_client::a_tiny_cancel_is_a_cancelled_generation`
    /// in `rust-providers/tests/integration/tiny_extraction_client.rs`.
    @Test("a Tiny cancel is a cancelled generation")
    func aTinyCancelIsACancelledGeneration() async throws {
        struct RawTemplateBody: Encodable { let prompt: String; let budget: FactWorkBudget }
        let descriptor = ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: [], tokenizerHash: "",
            architecture: "nuextract-coreai-tiny", precision: "q8", backendABI: "coreai-nuextract-v3",
            adapterVersion: "test", supportedTaskKinds: ["structured-generation"], languages: ["en"],
            inputLimit: 1_024, outputLimit: 64, installedBytes: 0, estimatedPeakBytes: 1)
        let backend = try await NuExtractRuntimeBackendFactory(makeExtractor: { _ in CancelledTiny() },
            unload: { _ in },
            observedMemory: { _, now in .init(residentBytes: nil, workerBytes: nil, sampledAt: now) })
            .load(descriptor: descriptor)
        let raw = try JSONEncoder().encode(RawTemplateBody(prompt: "p", budget: Self.budget))
        let extraction = try JSONEncoder().encode(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
            sourceText: "text", eligibleSourceSpans: [], maximumFacts: 4))
        for body in [raw, extraction] {
            let request = StructuredGenerationRequest(requestID: UUID(), renderedInput: body,
                maximumOutputTokens: 64, deadline: Date().addingTimeInterval(60))
            await #expect(throws: RuntimeFailure.cancelled) { _ = try await backend.generate(request) }
        }
    }

    /// Swift's engine actor with no engine and Rust's mootai child that cannot
    /// start both map to unavailableBackend for extraction requests.
    /// Rust twin: `mootai_host_tests::an_unavailable_mootai_host_is_unavailable_for_an_extraction_request`
    /// in `rust-providers/src/runtime_fact_extractor_mootai_tests.rs`.
    @Test("An unavailable mootai host is unavailable for an extraction request")
    func anUnavailableMootAIHostIsUnavailableForAnExtractionRequest() async throws {
        let backend = try await Self.unloadedInlineBackend()
        let extraction = FactExtractionRequest(sourceID: "source", sourceDigest: "digest", sourceText: "text",
            eligibleSourceSpans: [], maximumFacts: 4)
        let body = try JSONEncoder().encode(extraction)
        let request = StructuredGenerationRequest(requestID: UUID(), renderedInput: body,
            maximumOutputTokens: 64, deadline: Date().addingTimeInterval(60))
        await #expect(throws: RuntimeFailure.unavailableBackend) {
            _ = try await backend.generate(request)
        }
    }
}
