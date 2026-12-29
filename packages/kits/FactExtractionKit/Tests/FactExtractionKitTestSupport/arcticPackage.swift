import CryptoKit
import Foundation

private func sha(_ text: String) -> String { SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined() }

public func arcticPackage(conformance: URL, extra: [String: Any]) throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("arctic-policy-\(UUID().uuidString)")
    let templates = root.appendingPathComponent("templates")
    try FileManager.default.createDirectory(at: templates, withIntermediateDirectories: true)
    let body = try Data(contentsOf: conformance
        .appendingPathComponent("template_projection_v2_templates/age.json"))
    try body.write(to: templates.appendingPathComponent("age.json"))
    let fileSHA = sha(String(decoding: body, as: UTF8.self))
    var manifest: [String: Any] = ["schema_version": 1, "architecture": "arctic-cls-multihead-v1",
        "head_order": ["categories"], "heads": ["categories": ["kind": "multilabel", "labels": ["age"]]],
        "template_files_sha256": ["age.json": fileSHA],
        "template_sha256": sha("age.json\t\(fileSHA)\n"),
        "template_identity_format": "filename-tab-sha256-newline-v1"]
    manifest.merge(extra) { $1 }
    try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent("selector_manifest.json"))
    return root
}
