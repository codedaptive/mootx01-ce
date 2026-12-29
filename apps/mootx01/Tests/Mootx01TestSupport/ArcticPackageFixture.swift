import Foundation

/// A one-template standalone Arctic package (`arctic-cls-multihead-v1`) with
/// placeholder model bytes: the v4 `age` template, its categories head, a
/// `vocab.txt`, a `selector.aimodel` directory and its measured-peak receipt.
enum ArcticPackageFixture {
    static func make() throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("arctic-activation-\(UUID().uuidString)")
        do {
            try populate(root)
            return root
        } catch {
            // A failed write must not leave a half-written package in the temporary directory.
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    /// Writes the package files into `root`. `make` removes `root` if this throws.
    private static func populate(_ root: URL) throws {
        try FileManager.default.createDirectory(at: root.appendingPathComponent("templates"), withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("selector.aimodel"), withIntermediateDirectories: true)
        let conformance = try FinderPackageFixture.conformanceTemplates()
        let age = try Data(contentsOf: conformance.appendingPathComponent("age.json"))
        try age.write(to: root.appendingPathComponent("templates/age.json"))
        let fileSHA = FinderPackageFixture.sha(age)
        let manifest: [String: Any] = ["schema_version": 1, "architecture": "arctic-cls-multihead-v1",
            "head_order": ["categories"], "heads": ["categories": ["kind": "multilabel", "labels": ["age"]]],
            "template_files_sha256": ["age.json": fileSHA],
            "template_sha256": FinderPackageFixture.sha(Data("age.json\t\(fileSHA)\n".utf8)),
            "template_identity_format": "filename-tab-sha256-newline-v1"]
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent("selector_manifest.json"))
        try Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n".utf8).write(to: root.appendingPathComponent("vocab.txt"))
        try Data("placeholder".utf8).write(to: root.appendingPathComponent("selector.aimodel/weights.bin"))
        // The measured-peak receipt beside the selector asset (`ModelPackageReceipt.url(beside:)`).
        try Data(#"{"schema_version":1,"measured_peak_bytes":300000000}"#.utf8)
            .write(to: root.appendingPathComponent("selector.aimodel.export-receipt.json"))
    }
}
