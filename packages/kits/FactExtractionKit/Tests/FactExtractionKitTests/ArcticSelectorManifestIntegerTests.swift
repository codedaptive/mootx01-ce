import CryptoKit
import FactExtractionKit
import Foundation
import Testing
@testable import FactExtractionKitProviders

/// The standalone Arctic selector manifest's integers are integer literals
/// (`schema_version`, `top_k`), as the Rust port's serde types read them: a
/// float token is refused in both ports. Rust twin:
/// `rust-providers/src/arctic_selector/tests.rs:109` `the_standalone_manifests_integers_are_integer_literals`.
@Test("A float schema_version or top_k in a standalone Arctic manifest is refused")
func standaloneArcticManifestIntegersAreLiterals() throws {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("arctic-manifest-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: root.appendingPathComponent("templates"), withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: root) }
    let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("Conformance/template_projection_v2_templates")
    let age = try Data(contentsOf: conformance.appendingPathComponent("age.json"))
    try age.write(to: root.appendingPathComponent("templates/age.json"))
    func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }
    let fileSHA = sha(age)
    func manifest(schema: String, topK: String?) -> String {
        #"{"schema_version":\#(schema),"architecture":"arctic-cls-multihead-v1","head_order":["categories"],"heads":{"categories":{"kind":"multilabel","labels":["age"]}},"template_files_sha256":{"age.json":"\#(fileSHA)"},"template_sha256":"\#(sha(Data("age.json\t\(fileSHA)\n".utf8)))","template_identity_format":"filename-tab-sha256-newline-v1"\#(topK.map { #","top_k":\#($0)"# } ?? "")}"#
    }
    func write(_ text: String) throws { try Data(text.utf8).write(to: root.appendingPathComponent("selector_manifest.json")) }
    try write(manifest(schema: "1", topK: "2"))
    _ = try ArcticSelectorManifest(directory: root)
    for (schema, topK) in [("1.0", nil), ("1e0", nil), ("-1", nil), ("4294967297", nil), ("1", "2.0")] as [(String, String?)] {
        try write(manifest(schema: schema, topK: topK))
        #expect(throws: FactExtractionError.invalidRequest("invalid selector package manifest"), "\(schema) \(topK ?? "")") {
            _ = try ArcticSelectorManifest(directory: root)
        }
    }
}
