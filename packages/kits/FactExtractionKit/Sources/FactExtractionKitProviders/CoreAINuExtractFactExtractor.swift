@preconcurrency import Dispatch
import FactExtractionKit
import Foundation
import ModelRuntimeKit

#if os(macOS)
/// Native Swift client for the CoreAI NuExtract engine in the process's shared
/// mootai child (ModelRuntimeKit's `MootAIChild`, hosting the extractor's
/// `workerArguments`). The child owns the lifecycle and exclusively holds model
/// and KV-cache memory.
public actor CoreAINuExtractFactExtractor: FactExtractor, NativeFactPromptGenerator, RuntimeLoadCounting {
    public nonisolated let spec: FactExtractorModelSpec
    public nonisolated let executionIdentity: String?

    let child: MootAIChild
    let configuration: CoreAINuExtractWorkerConfiguration
    let requestTimeoutSeconds: TimeInterval

    /// The Tiny extractor of `assetURL` and `tokenizerURL` hosted in `child`,
    /// the process's mootai child: this client builds the requests and reads
    /// the answers; the child hosts the engine (`MootAIHosting.workerArguments`)
    /// and owns its memory, its idle exit and its recycle
    /// (`MootAIChildLimits`). A request that states no deadline is bounded by
    /// `requestTimeoutSeconds`.
    ///
    /// - Throws: `FactExtractionError.unavailable` when the asset, tokenizer
    ///   or timeout is unusable; `invalidRequest` for an invalid configuration.
    public init(
        child: MootAIChild,
        assetURL: URL,
        tokenizerURL: URL,
        modelVersion: String,
        prefillTokens: Int?,
        engine: CoreAINuExtractEngineKind = .tiny,
        maximumInputCharacters: Int = 12_000,
        maximumFactsPerSource: Int = 16,
        maximumNewTokens: Int = 1_024,
        preferredUnit: FactComputeUnit = .gpu,
        requestTimeoutSeconds: UInt64 = 60
    ) throws {
        try self.init(child: child, assetURL: assetURL, tokenizerURL: tokenizerURL, modelVersion: modelVersion,
            prefillTokens: prefillTokens, engine: engine, maximumInputCharacters: maximumInputCharacters,
            maximumFactsPerSource: maximumFactsPerSource, maximumNewTokens: maximumNewTokens,
            preferredUnit: preferredUnit, requestTimeout: TimeInterval(requestTimeoutSeconds))
    }

    /// Exists for tests to supply a sub-second request timeout (S-361).
    /// Production does not read a test override: the public initializer forwards
    /// its whole-second timeout unchanged through this same initialization path.
    init(
        child: MootAIChild,
        assetURL: URL,
        tokenizerURL: URL,
        modelVersion: String,
        prefillTokens: Int?,
        engine: CoreAINuExtractEngineKind = .tiny,
        maximumInputCharacters: Int = 12_000,
        maximumFactsPerSource: Int = 16,
        maximumNewTokens: Int = 1_024,
        preferredUnit: FactComputeUnit = .gpu,
        requestTimeout: TimeInterval
    ) throws {
        let configuration = try Self.configuration(
            assetURL: assetURL, tokenizerURL: tokenizerURL, modelVersion: modelVersion,
            prefillTokens: prefillTokens, engine: engine, maximumInputCharacters: maximumInputCharacters,
            maximumFactsPerSource: maximumFactsPerSource, maximumNewTokens: maximumNewTokens,
            preferredUnit: preferredUnit, boundsUsable: requestTimeout.isFinite && requestTimeout > 0,
            unusable: "NuExtract tokenizer or request timeout is unavailable")
        self.child = child
        self.configuration = configuration
        self.requestTimeoutSeconds = requestTimeout
        spec = configuration.spec
        executionIdentity = configuration.executionIdentity
    }

    /// The configuration hosted in the mootai child: the asset an `.aimodel`
    /// directory, the tokenizer a readable file, and the request timeout usable.
    ///
    /// - Throws: `FactExtractionError.unavailable` (with `unusable` when only
    ///   the bounds fail); `invalidRequest` for an invalid configuration.
    private static func configuration(
        assetURL: URL, tokenizerURL: URL, modelVersion: String, prefillTokens: Int?,
        engine: CoreAINuExtractEngineKind, maximumInputCharacters: Int, maximumFactsPerSource: Int,
        maximumNewTokens: Int, preferredUnit: FactComputeUnit, boundsUsable: Bool, unusable: String
    ) throws -> CoreAINuExtractWorkerConfiguration {
        let fileManager = FileManager.default
        var assetIsDirectory: ObjCBool = false
        guard fileManager.fileExists(
                atPath: assetURL.path, isDirectory: &assetIsDirectory),
              assetIsDirectory.boolValue,
              assetURL.pathExtension == "aimodel" else {
            throw FactExtractionError.unavailable(
                "NuExtract CoreAI asset is unavailable")
        }
        var tokenizerIsDirectory: ObjCBool = false
        guard fileManager.fileExists(
                atPath: tokenizerURL.path, isDirectory: &tokenizerIsDirectory),
              !tokenizerIsDirectory.boolValue,
              fileManager.isReadableFile(atPath: tokenizerURL.path),
              boundsUsable else {
            throw FactExtractionError.unavailable(unusable)
        }
        return try CoreAINuExtractWorkerConfiguration(
            assetURL: assetURL,
            tokenizerURL: tokenizerURL,
            modelVersion: modelVersion,
            prefillTokens: prefillTokens,
            engine: engine,
            maximumInputCharacters: maximumInputCharacters,
            maximumFactsPerSource: maximumFactsPerSource,
            maximumNewTokens: maximumNewTokens,
            preferredUnit: preferredUnit)
    }
}
#endif
