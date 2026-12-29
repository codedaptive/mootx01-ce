import Foundation
import MootProductIdentity

extension RequiredModels {
    private static let colSmallID = "llmlingua2-mbert-v1"

    static func recallCompressionValues(_ package: Package,
                                        packageDirectory: URL) -> [(key: String, value: MootProductIdentity.Settings.SettingValue)] {
        guard package.id == colSmallID else { return [] }
        func pinPath(_ matches: (String) -> Bool) -> String? {
            package.pins.first { matches($0.path) }.map { packageDirectory.appendingPathComponent($0.path).path }
        }
        let optional: [(key: String, value: String?)] = [
            ("model", "mbert"),
            ("version", package.releaseTag),
            ("precision", package.platform == "apple" ? "fp16" : nil),
            ("coreai_asset", pinPath { $0.hasSuffix(".aimodel") }),
            ("onnx_model", pinPath { $0.hasSuffix(".onnx") }),
            ("tokenizer_json", pinPath { $0 == "tokenizer.json" }),
            ("budget_tokenizer", pinPath { $0 == "cl100k_base.tiktoken" }),
        ]
        return [(key: "enabled", value: .bool(true))]
            + optional.compactMap { entry in entry.value.map { (key: entry.key, value: .string($0)) } }
    }
}
