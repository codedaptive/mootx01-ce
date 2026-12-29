import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing

@Suite struct FactJudgePackageRulesTests {
    static let digest = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf"
    static let crossEncoderFiles = [("model.aimodel/main.mlirb", "dummy"), ("tokenizer.json", "{}")]
    static let stubFiles = [("stub_judge_table.json", #"{"default_confidence": 0.5, "entries": []}"#)]
    static var crossEncoderManifest: [String: Any] {
        ["schema_version": 2, "architecture": "cross-encoder-judge-v1", "runtime": "coreai",
         "prompt_format": "cross-encoder-nli-chunkmax-v1", "template_sha256": digest,
         "files": ["model": "model.aimodel", "tokenizer": "tokenizer.json"], "max_tokens": 512]
    }
    static var stubManifest: [String: Any] {
        ["schema_version": 2, "architecture": "stub-judge-v1", "prompt_format": "judge-prompt-v1", "template_sha256": digest]
    }

    static func refusal(_ files: [(String, String)], _ manifest: [String: Any], rawToken: String? = nil,
                        unpinned: Set<String> = []) throws -> String {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        var pins: [String: String] = [:]
        for (path, text) in files {
            let url = root.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            let data = Data(text.utf8)
            try data.write(to: url)
            if unpinned.contains(path) { continue }
            pins[path] = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        }
        var manifest = manifest
        manifest["files_sha256"] = pins
        var json = String(decoding: try JSONSerialization.data(withJSONObject: manifest), as: UTF8.self)
        if let rawToken { json = json.replacingOccurrences(of: "\"FLOAT_TOKEN\"", with: rawToken) }
        try Data(json.utf8).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        do {
            _ = try FactJudgePackage(directory: root, templateSHA256: digest)
            return "loaded"
        } catch FactExtractionError.invalidRequest(let reason) { return reason }
    }

    static func with(_ base: [String: Any], _ key: String, _ value: Any?) -> [String: Any] {
        var manifest = base
        manifest[key] = value
        return manifest
    }

    @Test func aPackageWithBadFieldsIsRefusedWithItsReason() throws {
        let invalidPath = "judge files name an invalid path"
        let outside = "judge max_tokens is outside 1...2047"
        let unsupportedSchema = "unsupported judge manifest schema_version"
        let stubRefusal = "the stub judge takes no runtime, files or max_tokens"
        let base = Self.crossEncoderManifest
        let rows: [(String, [(String, String)], [String: Any], String?, String)] = [
            ("runtime onnx", Self.crossEncoderFiles, Self.with(base, "runtime", "onnx"), nil,
             "judge package is for the onnx runtime; this port runs coreai"),
            ("runtime candle", Self.crossEncoderFiles, Self.with(base, "runtime", "candle"), nil,
             "judge package is for the candle runtime; this port runs coreai"),
            ("runtime mlx", Self.crossEncoderFiles, Self.with(base, "runtime", "mlx"), nil, "unsupported judge runtime"),
            ("no runtime", Self.crossEncoderFiles, Self.with(base, "runtime", nil), nil, "judge package names no runtime"),
            ("laya-judge-v1", Self.crossEncoderFiles, Self.with(base, "architecture", "laya-judge-v1"), nil, "unsupported judge architecture"),
            ("bonsai-heads-v1", Self.crossEncoderFiles, Self.with(base, "architecture", "bonsai-heads-v1"), nil, "unsupported judge architecture"),
            ("bonsai-lora-v1", Self.crossEncoderFiles, Self.with(base, "architecture", "bonsai-lora-v1"), nil, "unsupported judge architecture"),
            ("prompt_format v2", Self.crossEncoderFiles, Self.with(base, "prompt_format", "cross-encoder-nli-chunkmax-v2"), nil,
             "judge prompt_format is not the architecture's own"),
            ("empty prompt_format", Self.crossEncoderFiles, Self.with(base, "prompt_format", ""), nil, "judge prompt_format is empty"),
            ("no files", Self.crossEncoderFiles, Self.with(base, "files", nil), nil, "judge package names no files"),
            ("model only", Self.crossEncoderFiles, Self.with(base, "files", ["model": "model.aimodel"]), nil, "judge files name the wrong roles"),
            ("extra adapter", Self.crossEncoderFiles,
             Self.with(base, "files", ["model": "model.aimodel", "tokenizer": "tokenizer.json", "adapter": "x"]), nil,
             "judge files name the wrong roles"),
            ("../ path", Self.crossEncoderFiles, Self.with(base, "files", ["model": "../model.aimodel", "tokenizer": "tokenizer.json"]), nil, invalidPath),
            ("/ path", Self.crossEncoderFiles, Self.with(base, "files", ["model": "/model.aimodel", "tokenizer": "tokenizer.json"]), nil, invalidPath),
            ("./ path", Self.crossEncoderFiles, Self.with(base, "files", ["model": "./model.aimodel", "tokenizer": "tokenizer.json"]), nil, invalidPath),
            ("tokenizer names export receipt", [("model.aimodel/main.mlirb", "dummy"), ("export-receipt.json", "{}")],
             Self.with(base, "files", ["model": "model.aimodel", "tokenizer": "export-receipt.json"]), nil,
             "judge package role names the export receipt"),
            ("model names export receipt", Self.crossEncoderFiles + [("export-receipt.json", "{}")],
             Self.with(base, "files", ["model": "export-receipt.json", "tokenizer": "tokenizer.json"]), nil,
             "judge package role names the export receipt"),
            ("tokenizer names mixed-case export receipt", [("model.aimodel/main.mlirb", "dummy"), ("Export-Receipt.json", "{}")],
             Self.with(base, "files", ["model": "model.aimodel", "tokenizer": "Export-Receipt.json"]), nil,
             "judge package role names the export receipt"),
            ("unpinned model", Self.crossEncoderFiles, Self.with(base, "files", ["model": "other.aimodel", "tokenizer": "tokenizer.json"]), nil,
             "judge files name a file files_sha256 does not pin"),
            ("another library", Self.crossEncoderFiles, Self.with(base, "template_sha256", "another-library"), nil,
             "judge template_sha256 differs from the selector library digest"),
            ("no max_tokens", Self.crossEncoderFiles, Self.with(base, "max_tokens", nil), nil, "judge package names no max_tokens"),
            ("max_tokens 0", Self.crossEncoderFiles, Self.with(base, "max_tokens", 0), nil, outside),
            ("max_tokens 2048", Self.crossEncoderFiles, Self.with(base, "max_tokens", 2048), nil, outside),
            ("max_tokens -1", Self.crossEncoderFiles, Self.with(base, "max_tokens", -1), nil, outside),
            ("max_tokens 10.5", Self.crossEncoderFiles, Self.with(base, "max_tokens", 10.5), nil, "judge manifest is invalid"),
            ("max_tokens 1024.0", Self.crossEncoderFiles, Self.with(base, "max_tokens", "FLOAT_TOKEN"), "1024.0", "judge manifest is invalid"),
            ("schema_version 2.0", Self.crossEncoderFiles, Self.with(base, "schema_version", "FLOAT_TOKEN"), "2.0", "judge manifest is invalid"),
            ("schema_version -1", Self.crossEncoderFiles, Self.with(base, "schema_version", -1), nil, unsupportedSchema),
            ("schema_version 4294967298", Self.crossEncoderFiles, Self.with(base, "schema_version", 4_294_967_298), nil, unsupportedSchema),
            ("stub with runtime", Self.stubFiles, Self.with(Self.stubManifest, "runtime", "coreai"), nil, stubRefusal),
            ("stub with max_tokens", Self.stubFiles, Self.with(Self.stubManifest, "max_tokens", 512), nil, stubRefusal)
        ]
        for (name, files, manifest, rawToken, reason) in rows {
            #expect(try Self.refusal(files, manifest, rawToken: rawToken) == reason, "\(name)")
        }

        let receipt = "export-receipt.json"
        let manifest = Self.with(base, "files", ["model": "model.aimodel", "tokenizer": receipt])
        let receiptRows: [(String, String, Set<String>)] = [
            ("oversize", String(repeating: "x", count: ModelReceiptFile.maximumBytes + 1), []),
            ("unpinned", "{}", [receipt])
        ]
        for (name, text, unpinned) in receiptRows {
            let files = [("model.aimodel/main.mlirb", "dummy"), (receipt, text)]
            #expect(try Self.refusal(files, manifest, unpinned: unpinned) == "judge package role names the export receipt",
                    "tokenizer names \(name) export receipt")
        }
    }
}
