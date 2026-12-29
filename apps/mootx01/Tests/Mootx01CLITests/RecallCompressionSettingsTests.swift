import Foundation
import MootProductIdentity
import Testing
@testable import mootx01

@Suite("recall_compression settings after COL-small installs")
struct RecallCompressionSettingsTests {
    struct Row<Expected: Sendable>: Sendable, CustomTestStringConvertible {
        let name: String
        let input: String?
        let key: String
        let expected: Expected
        var testDescription: String { name }
        init(_ name: String, _ input: String?, key: String = "ort_library", _ expected: Expected) {
            (self.name, self.input, self.key, self.expected) = (name, input, key, expected)
        }
    }

    typealias Pairs = [(key: String, value: MootProductIdentity.Settings.SettingValue)]

    static let digest = String(repeating: "a", count: 64)
    static let directory = URL(fileURLWithPath: "/m/llmlingua2-mbert-v1")

    static func package(id: String = "llmlingua2-mbert-v1", platform: String, pins: [(String, Bool)]) -> RequiredModels.Package {
        RequiredModels.Package(id: id, platform: platform, releaseTag: "models-llmlingua2-mbert-v1", asset: "a.tar.gz",
                               sha256: digest, pins: pins.map { RequiredModels.Pin(path: $0.0, sha256: digest, isDirectory: $0.1) })
    }

    static let apple = package(platform: "apple",
                               pins: [("model.aimodel", true), ("tokenizer.json", false), ("cl100k_base.tiktoken", false)])

    static func parse(_ json: String) throws -> Any {
        try JSONSerialization.jsonObject(with: Data(json.utf8), options: .fragmentsAllowed)
    }

    @Test(arguments: [
        Row<Pairs>("apple", "apple", [
            (key: "enabled", value: .bool(true)), (key: "model", value: .string("mbert")),
            (key: "version", value: .string("models-llmlingua2-mbert-v1")), (key: "precision", value: .string("fp16")),
            (key: "coreai_asset", value: .string("/m/llmlingua2-mbert-v1/model.aimodel")),
            (key: "tokenizer_json", value: .string("/m/llmlingua2-mbert-v1/tokenizer.json")),
            (key: "budget_tokenizer", value: .string("/m/llmlingua2-mbert-v1/cl100k_base.tiktoken"))]),
        Row<Pairs>("linux", "linux", [
            (key: "enabled", value: .bool(true)), (key: "model", value: .string("mbert")),
            (key: "version", value: .string("models-llmlingua2-mbert-v1")),
            (key: "onnx_model", value: .string("/m/llmlingua2-mbert-v1/COL-small-onnx-fp16-digits-r1_l512.onnx")),
            (key: "tokenizer_json", value: .string("/m/llmlingua2-mbert-v1/tokenizer.json")),
            (key: "budget_tokenizer", value: .string("/m/llmlingua2-mbert-v1/cl100k_base.tiktoken"))]),
        Row<Pairs>("other id", "other", []),
    ])
    func recallCompressionValuesCases(_ row: Row<Pairs>) {
        let package = switch row.input {
        case "linux": Self.package(platform: "linux", pins: [("COL-small-onnx-fp16-digits-r1_l512.onnx", false),
                                                              ("COL-small-onnx-fp16-digits.weights", false),
                                                              ("tokenizer.json", false), ("cl100k_base.tiktoken", false)])
        case "other": Self.package(id: "arctic-embed-s-w60", platform: "apple", pins: [("model.aimodel", true)])
        default: Self.apple
        }
        let values = RequiredModels.recallCompressionValues(package, packageDirectory: Self.directory)
        #expect(values.map(\.key) == row.expected.map(\.key))
        #expect(values.map(\.value) == row.expected.map(\.value))
    }

    @Test(arguments: [
        Row("no config", nil, [
            "recall_compression.enabled set to true", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("empty", "{}", [
            "recall_compression.enabled set to true", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("enabled true", #"{"recall_compression":{"enabled":true}}"#, [
            "recall_compression.enabled already set; left as is", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("enabled false", #"{"recall_compression":{"enabled":false}}"#, [
            "recall_compression.enabled already set; left as is", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("enabled string", #"{"recall_compression":{"enabled":"true"}}"#, [
            "recall_compression.enabled already set; left as is", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("enabled null", #"{"recall_compression":{"enabled":null}}"#, [
            "recall_compression.enabled already set; left as is", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("enabled in a profile only", #"{"recall_compression":{"profiles":{"mbert":{"enabled":false}}}}"#, [
            "recall_compression.enabled set to true", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("model set", #"{"recall_compression":{"model":"xlmr"}}"#, [
            "recall_compression.enabled set to true", "recall_compression.model already set; left as is",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json set to /m/llmlingua2-mbert-v1/tokenizer.json",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
        Row("profile tokenizer", #"{"recall_compression":{"profiles":{"mbert":{"tokenizer_json":"/t"}}}}"#, [
            "recall_compression.enabled set to true", "recall_compression.model set to mbert",
            "recall_compression.version set to models-llmlingua2-mbert-v1", "recall_compression.precision set to fp16",
            "recall_compression.coreai_asset set to /m/llmlingua2-mbert-v1/model.aimodel",
            "recall_compression.tokenizer_json already set; left as is",
            "recall_compression.budget_tokenizer set to /m/llmlingua2-mbert-v1/cl100k_base.tiktoken"]),
    ])
    func recallKeyOutcomesCases(_ row: Row<[String]>) throws {
        let values = RequiredModels.recallCompressionValues(Self.apple, packageDirectory: Self.directory)
        let outcomes = RequiredModels.recallKeyOutcomes(values, root: try row.input.map(Self.parse))
        #expect(outcomes.map(\.line) == row.expected)
        if row.expected.first == "recall_compression.enabled set to true" {
            #expect(outcomes.first == .written(key: "enabled", value: .bool(true)))
        }
    }

    @Test(arguments: [
        Row("empty", "{}", false),
        Row("other key only", #"{"recall_compression":{"enabled":true}}"#, false),
        Row("other section", #"{"fact_extraction":{"ort_library":"other"}}"#, false),
        Row("profiles without key", #"{"recall_compression":{"profiles":{"a":{"model":"x"}}}}"#, false),
        Row("root null", "null", false),
        Row("section not object", #"{"recall_compression":7}"#, false),
        Row("profiles array", #"{"recall_compression":{"profiles":[1,2]}}"#, false),
        Row("profile null", #"{"recall_compression":{"profiles":{"a":null}}}"#, false),
        Row("top-level string", #"{"recall_compression":{"ort_library":"/lib"}}"#, true),
        Row("top-level null", #"{"recall_compression":{"ort_library":null}}"#, true),
        Row("profile false", #"{"recall_compression":{"profiles":{"a":{},"x":{"ort_library":false}}}}"#, true),
        Row("profile tokenizer", #"{"recall_compression":{"profiles":{"mbert":{"tokenizer_json":"/t"}}}}"#,
            key: "tokenizer_json", true),
    ])
    func namesRecallKeyCases(_ row: Row<Bool>) throws {
        #expect(RequiredModels.namesRecallKey(try Self.parse(row.input ?? "null"), key: row.key) == row.expected)
    }
}
