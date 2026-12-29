import CryptoKit
import FactExtractionKitProviders
import Foundation

public enum FactJudgeStageVector {
    public static func vector(_ file: String = #filePath) -> [String: Any] {
        let parts = URL(fileURLWithPath: file).pathComponents
        let tests = parts[...parts.lastIndex(of: "Tests")!]
        let url = URL(fileURLWithPath: NSString.path(withComponents: Array(tests))).appendingPathComponent("Conformance/fact_judge_stage_v2.json")
        return try! JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! [String: Any]
    }
    public struct Span: Sendable {
        public let text: String; public let templates: [String]; public let raw: String
        public init(text: String, templates: [String], raw: String) { self.text = text; self.templates = templates; self.raw = raw }
    }
    public static func spans(_ file: String = #filePath) -> [Span] {
        (vector(file)["spans"] as! [[String: Any]]).map {
            Span(text: $0["text"] as! String, templates: $0["templates"] as! [String], raw: $0["raw_output"] as! String)
        }
    }
    public static func digest(_ file: String = #filePath) -> String { vector(file)["library_digest"] as! String }

    public static func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }

    public static func package(_ packageCase: [String: Any], file: String = #filePath) throws -> URL {
        let stage = Self.vector(file)
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("fact-judge-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        func write(_ relative: String, _ data: Data) throws {
            let url = root.appendingPathComponent(relative)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try data.write(to: url)
        }
        var hashes: [String: Any] = [:]
        let table = try JSONSerialization.data(withJSONObject: packageCase["table"] ?? stage["stub_table"]!)
        try write(StubFactJudge.tableName, table); hashes[StubFactJudge.tableName] = sha(table)
        for (path, text) in packageCase["files"] as? [String: String] ?? [:] {
            try write(path, Data(text.utf8)); hashes[path] = sha(Data(text.utf8))
        }
        for (path, hash) in packageCase["files_sha256"] as? [String: String] ?? [:] { hashes[path] = hash }
        for (path, text) in packageCase["unlisted_files"] as? [String: String] ?? [:] { try write(path, Data(text.utf8)) }
        var manifest = stage["base_manifest"] as! [String: Any]
        manifest["files_sha256"] = hashes
        for (key, value) in packageCase["manifest"] as? [String: Any] ?? [:] { manifest[key] = value }
        for key in packageCase["remove"] as? [String] ?? [] { manifest.removeValue(forKey: key) }
        try write(FactJudgePackage.manifestName, JSONSerialization.data(withJSONObject: manifest))
        return root
    }
}
