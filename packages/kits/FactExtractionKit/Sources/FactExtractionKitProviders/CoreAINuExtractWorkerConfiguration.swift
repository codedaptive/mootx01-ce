import FactExtractionKit
import Foundation

public struct CoreAINuExtractWorkerConfiguration: Sendable, Equatable {
    public let assetURL: URL
    public let tokenizerURL: URL
    public let engine: CoreAINuExtractEngineKind
    public let modelVersion: String
    public let maximumInputCharacters: Int
    public let maximumFactsPerSource: Int
    public let maximumNewTokens: Int
    public let prefillTokens: Int?
    /// The unit the Tiny prefers (`fact_extraction.extractor_unit`): the GPU
    /// by default, the Neural Engine for the trial. The compute ladder moves
    /// down from it. Passed to `mootai serve` as `--extractor-unit`.
    public let preferredUnit: FactComputeUnit

    public init(
        assetURL: URL,
        tokenizerURL: URL,
        modelVersion: String,
        prefillTokens: Int?,
        engine: CoreAINuExtractEngineKind = .tiny,
        maximumInputCharacters: Int = 12_000,
        maximumFactsPerSource: Int = 16,
        maximumNewTokens: Int = 1_024,
        preferredUnit: FactComputeUnit = .gpu
    ) throws {
        guard assetURL.isFileURL, tokenizerURL.isFileURL,
              !modelVersion.isEmpty,
              maximumInputCharacters > 0,
              maximumFactsPerSource > 0,
              maximumNewTokens > 0,
              prefillTokens.map({ $0 > 0 }) ?? true else {
            throw FactExtractionError.invalidRequest(
                "NuExtract worker configuration contains an invalid path, empty identity, or zero bound")
        }
        self.assetURL = assetURL
        self.tokenizerURL = tokenizerURL
        self.engine = engine
        self.modelVersion = modelVersion
        self.maximumInputCharacters = maximumInputCharacters
        self.maximumFactsPerSource = maximumFactsPerSource
        self.maximumNewTokens = maximumNewTokens
        self.prefillTokens = prefillTokens ?? NuExtractPrefillShape.fixedWidth(assetURL: assetURL)
        self.preferredUnit = preferredUnit
    }

    public var workerArguments: [String] {
        ["--asset", assetURL.path,
         "--tokenizer", tokenizerURL.path,
         "--model-version", modelVersion,
         "--engine", engine.rawValue,
         "--maximum-input-characters", String(maximumInputCharacters),
         "--maximum-facts", String(maximumFactsPerSource),
         "--maximum-new-tokens", String(maximumNewTokens),
         "--prefill-tokens", String(prefillTokens ?? NuExtractPrefillShape.defaultTokens),
         "--extractor-unit", preferredUnit.rawValue]
    }

    /// The unit `mootai serve`'s `--extractor-unit` names
    /// (`FactComputeUnit`'s spelling); nil for any other text.
    public static func preferredUnit(named name: String) -> FactComputeUnit? {
        FactComputeUnit(rawValue: name)
    }

    /// The caller's model revision identifies immutable assets; host settings
    /// that affect output are included independently of process lifecycle.
    /// The preferred unit is a field only when it is not the default GPU, so
    /// an identity recorded without it still matches.
    var executionIdentity: String {
        var fields = ["engine": engine.rawValue, "modelVersion": modelVersion,
            "asset": assetURL.standardizedFileURL.path, "tokenizer": tokenizerURL.standardizedFileURL.path,
            "input": String(maximumInputCharacters), "facts": String(maximumFactsPerSource),
            "output": String(maximumNewTokens)]
        if let prefillTokens { fields["prefill"] = String(prefillTokens) }
        if preferredUnit != .gpu { fields["unit"] = preferredUnit.rawValue }
        return String(decoding: (try? JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys, .withoutEscapingSlashes])) ?? Data(), as: UTF8.self)
    }

    var spec: FactExtractorModelSpec {
        return FactExtractorModelSpec(
            providerID: "apple-coreai-nuextract-worker",
            modelID: "numind/NuExtract-1.5-tiny",
            modelVersion: modelVersion,
            schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel,
            maximumInputCharacters: maximumInputCharacters,
            maximumFactsPerSource: maximumFactsPerSource)
    }
}
