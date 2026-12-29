// Past 150 lines: the loading initializer sits in the type's body so Swift synthesizes no memberwise initializer.
import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

public struct FactJudgePackage: Sendable {
    /// The manifest's filename in the package directory.
    public static let manifestName = "judge_manifest.json"
    /// The test-only table judge's architecture id.
    public static let stubArchitecture = "stub-judge-v1"
    /// The NLI cross-encoder judge, its P(true) the maximum over premise chunks.
    public static let crossEncoderArchitecture = "cross-encoder-judge-v1"
    /// The NLI cross-encoder judge whose asset has one function pair per rung
    /// and returns raw scores, softmaxed on the host (`CrossEncoderV2Manifest`).
    public static let crossEncoderV2Architecture = "cross-encoder-judge-v2"
    /// The runtime this port runs a model judge on.
    public static let coreAIRuntime = "coreai"
    public static let candleRuntime = "candle"
    /// The Rust port's cross-encoder runtime; a package for it is refused here by name.
    public static let onnxRuntime = "onnx"
    /// The manifest schema this loader reads.
    public static let schemaVersion = 2

    public let architecture: String
    /// `coreai` for a model judge's package, nil for the stub.
    public let runtime: String?
    public let promptFormat: String
    public let templateSHA256: String
    /// SHA-256 of the manifest bytes. It covers the architecture, the
    /// template digest and every file hash, so the activation folds it into the
    /// extractor's execution identity: changing the judge re-extracts.
    public let identity: String
    /// The package directory.
    public let directory: URL
    /// Package-relative path → SHA-256 of every file but the manifest, as the
    /// manifest pins them and this package verified them.
    public let filesSHA256: [String: String]
    /// The judge, built when the package is read. A model judge's Core AI
    /// assets compile on its first call, so an uncalled judge holds no model.
    public let judge: any FactJudge
    /// The manifest's `default_switch` and `default_cut`.
    public let defaults: FactJudgeDefaults
    /// Builds a judge over the package's validated files, as `judge` was.
    let make: @Sendable () throws -> any FactJudge

    public func freshJudge() throws -> any FactJudge { try make() }

    private static func ownPromptFormat(_ architecture: String) -> String {
        architecture == crossEncoderV2Architecture ? CrossEncoderPromptFormat.chunkmaxV2.rawValue : CrossEncoderPromptFormat.chunkmaxV1.rawValue
    }

    public init(directory: URL, templateSHA256 expectedTemplateSHA256: String) throws {
        let bytes: Data
        do { bytes = try Data(contentsOf: directory.appendingPathComponent(Self.manifestName)) }
        catch { throw FactExtractionError.invalidRequest("judge manifest is unreadable") }
        let defaults = try FactJudgeDefaults.fromManifest(bytes)
        guard let manifest = try? JSONDecoder().decode(Manifest.self, from: bytes),
              JSONIntegerLiteral.keysAreIntegerLiterals(bytes, keys: ["schema_version", "max_tokens"]) else {
            throw FactExtractionError.invalidRequest("judge manifest is invalid")
        }
        guard manifest.schema_version == Self.schemaVersion else { throw FactExtractionError.invalidRequest("unsupported judge manifest schema_version") }
        let model: Bool
        switch manifest.architecture {
        case Self.stubArchitecture: model = false
        case Self.crossEncoderArchitecture, Self.crossEncoderV2Architecture: model = true
        default: throw FactExtractionError.invalidRequest("unsupported judge architecture")
        }
        if model {
            switch manifest.runtime {
            case Self.coreAIRuntime?: break
            case Self.candleRuntime?: throw FactExtractionError.invalidRequest("judge package is for the candle runtime; this port runs coreai")
            case Self.onnxRuntime?: throw FactExtractionError.invalidRequest("judge package is for the onnx runtime; this port runs coreai")
            case .some: throw FactExtractionError.invalidRequest("unsupported judge runtime")
            case nil: throw FactExtractionError.invalidRequest("judge package names no runtime")
            }
        } else if manifest.runtime != nil || manifest.files != nil || manifest.max_tokens != nil {
            throw FactExtractionError.invalidRequest("the stub judge takes no runtime, files or max_tokens")
        }
        guard !manifest.prompt_format.isEmpty else { throw FactExtractionError.invalidRequest("judge prompt_format is empty") }
        if model, manifest.prompt_format != Self.ownPromptFormat(manifest.architecture) {
            throw FactExtractionError.invalidRequest("judge prompt_format is not the architecture's own")
        }
        var maxTokens: Int?
        if model {
            guard let value = manifest.max_tokens else { throw FactExtractionError.invalidRequest("judge package names no max_tokens") }
            guard (1...BonsaiJudgeText.tokenCap).contains(value) else { throw FactExtractionError.invalidRequest("judge max_tokens is outside 1...2047") }
            maxTokens = value
        }
        guard manifest.template_sha256 == expectedTemplateSHA256 else {
            throw FactExtractionError.invalidRequest("judge template_sha256 differs from the selector library digest")
        }
        let files = model ? try Self.checkRoles(manifest) : nil
        let startChip = model ? try FactJudgeStartChip.preferredUnit(manifest: bytes) : .neuralEngine
        var crossEncoder: CrossEncoderV2Manifest?
        if let files, let maxTokens, manifest.architecture == Self.crossEncoderV2Architecture {
            crossEncoder = try CrossEncoderV2Manifest(bytes, maxTokens: maxTokens, files: files, filesSHA256: manifest.files_sha256)
        }
        try Self.verifyFiles(directory: directory, filesSHA256: manifest.files_sha256)
        architecture = manifest.architecture
        runtime = manifest.runtime
        promptFormat = manifest.prompt_format
        templateSHA256 = manifest.template_sha256
        identity = SelectorTemplatePackage.sha256(bytes)
        self.defaults = defaults
        self.directory = directory
        filesSHA256 = manifest.files_sha256
        if let files {
            let filesSHA256 = manifest.files_sha256, maxTokens = maxTokens!, crossEncoder = crossEncoder, startChip = startChip
            let fileRoles = Self.coreAIRoles.filter { !$0.value }.keys.compactMap { files[$0] }
            make = {
                do { try Self.verifyPinnedFiles(directory: directory, paths: fileRoles, filesSHA256: filesSHA256) }
                catch { throw FactExtractionError.invalidRequest("judge package files changed before the model loaded") }
                return VerifiedFactJudge(try Self.modelJudge(directory: directory, files: files,
                                                             maxTokens: maxTokens, crossEncoder: crossEncoder,
                                                             startChip: startChip)) {
                    try Self.verifyFiles(directory: directory, filesSHA256: filesSHA256)
                }
            }
        } else {
            let table: Data
            do { table = try Data(contentsOf: directory.appendingPathComponent(StubFactJudge.tableName)) }
            catch { throw FactExtractionError.invalidRequest("stub judge table is unreadable") }
            let stub = try StubFactJudge(tableData: table)
            make = { stub }
        }
        judge = try make()
    }

    struct Manifest: Decodable {
        let schema_version: Int
        let architecture: String
        let prompt_format: String
        let template_sha256: String
        let files_sha256: [String: String]
        let runtime: String?
        let files: [String: String]?
        let max_tokens: Int?
    }
}
