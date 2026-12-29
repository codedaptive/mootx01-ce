#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

public actor CoreAINuExtractInlineFactExtractor: FactExtractor, NativeFactPromptGenerator, RuntimeLoadCounting {
    public nonisolated let spec: FactExtractorModelSpec
    public nonisolated let executionIdentity: String?
    private var run: (@Sendable (FactExtractionRequest) async throws -> FactExtractionResponse)?
    private let configuration: CoreAINuExtractWorkerConfiguration?
    private var nativeRuntime: CoreAINuExtractRuntime?
    private let aroundLoad: AroundLoad?
    private let placements: ModelPlacements
    private let claim: CoreAITinyLoadClaim
    private let load: Load
    private var loading: Task<CoreAINuExtractRuntime, any Error>?
    private(set) var joinedLoads = 0

    public typealias AroundLoad = @Sendable () -> @Sendable () -> Void
    typealias Load = @Sendable (CoreAINuExtractWorkerConfiguration, ModelPlacements) async throws
        -> CoreAINuExtractRuntime

    static let nativeLoad: Load = { try await CoreAINuExtractRuntime(configuration: $0, placements: $1) }

    /// Host the engine in the mootai child from its extraction configuration.
    public init(configuration: CoreAINuExtractWorkerConfiguration, aroundLoad: AroundLoad? = nil,
                placements: ModelPlacements = .shared) {
        self.init(configuration: configuration, aroundLoad: aroundLoad, placements: placements, claim: .process)
    }

    init(configuration: CoreAINuExtractWorkerConfiguration, aroundLoad: AroundLoad?, placements: ModelPlacements,
         claim: CoreAITinyLoadClaim,
         load: @escaping Load = nativeLoad) {
        self.spec = Self.inlineSpec(configuration.spec)
        self.executionIdentity = configuration.executionIdentity
        self.configuration = configuration
        self.run = nil
        self.aroundLoad = aroundLoad
        self.placements = placements
        self.claim = claim
        self.load = load
    }

    public init(spec: FactExtractorModelSpec,
                run: @escaping @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse) {
        self.spec = spec
        self.executionIdentity = nil
        self.configuration = nil
        self.run = run
        self.aroundLoad = nil
        self.placements = .shared
        self.claim = .process
        self.load = Self.nativeLoad
    }

    /// The worker's spec with the host named in the provider id, so a fact
    /// row records which host extracted it.
    public static func inlineSpec(_ spec: FactExtractorModelSpec) -> FactExtractorModelSpec {
        FactExtractorModelSpec(
            providerID: "apple-coreai-nuextract-inline",
            modelID: spec.modelID,
            modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion,
            extractorKind: spec.extractorKind,
            maximumInputCharacters: spec.maximumInputCharacters,
            maximumFactsPerSource: spec.maximumFactsPerSource)
    }

    /// 1 once the engine has compiled the asset, 0 before: the runtime
    /// re-verifies the package after the compile.
    public func loadGeneration() -> UInt64 { nativeRuntime == nil ? 0 : 1 }

    func runtime() async throws -> CoreAINuExtractRuntime {
        if let nativeRuntime { return nativeRuntime }
        guard let configuration else { throw FactExtractionError.unavailable("NuExtract engine has no native configuration") }
        let task: Task<CoreAINuExtractRuntime, any Error>
        if let loading {
            joinedLoads += 1
            task = loading
        } else {
            task = startLoad(configuration)
            loading = task
        }
        let loaded = try await task.value
        nativeRuntime = loaded
        return loaded
    }

    func loaded() async throws {
        guard configuration != nil else { return }
        _ = try await runtime()
    }

    private func startLoad(_ configuration: CoreAINuExtractWorkerConfiguration) -> Task<CoreAINuExtractRuntime, any Error> {
        Task { [aroundLoad, claim, load, placements] in
            let finished = aroundLoad?()
            defer { finished?() }
            do {
                try claim.claim()
                do { return try await load(configuration, placements) } catch {
                    claim.release()
                    throw error
                }
            } catch {
                loading = nil
                throw error
            }
        }
    }

    public func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
        try await runtime().generatePrompt(prompt, budget: budget)
    }

    public func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        if run == nil, configuration != nil {
            let runtime = try await self.runtime()
            run = { request in try await runtime.extract(request) }
        }
        guard let run else {
            throw FactExtractionError.unavailable("NuExtract engine is unavailable")
        }
        return try await run(request)
    }
}
#endif
