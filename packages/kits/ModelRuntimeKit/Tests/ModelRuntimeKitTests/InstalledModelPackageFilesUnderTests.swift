import ModelRuntimeKit
import Testing

@Suite("Installed model package asset files")
struct InstalledModelPackageFilesUnderTests {
    @Test(arguments: [
        ("model.aimodel", ["model.aimodel/model.mil", "model.aimodel/weights/w.bin"], ["b", "a"]),
        ("graph.onnx", ["graph.onnx"], ["d"]),
    ])
    func filesUnder(asset: String, paths: [String], digestDigits: [String]) throws {
        let digest = String(repeating: "0", count: 64)
        let record = try InstalledModelPackage(id: "base", kind: "base", runtime: "coreai", archiveSHA256: digest,
            weightsID: "base@\(digest)", files: [
                .init(path: "model.aimodel/weights/w.bin", sha256: String(repeating: "a", count: 64), bytes: 1),
                .init(path: "model.aimodel/model.mil", sha256: String(repeating: "b", count: 64), bytes: 2),
                .init(path: "model.aimodel2/x", sha256: String(repeating: "c", count: 64), bytes: 3),
                .init(path: "graph.onnx", sha256: String(repeating: "d", count: 64), bytes: 4),
                .init(path: "base-manifest.json", sha256: String(repeating: "e", count: 64), bytes: 5),
            ])
        let pins = record.files(under: asset)
        #expect(pins.map(\.path) == paths)
        #expect(pins.map(\.sha256) == digestDigits.map { String(repeating: $0, count: 64) })
    }
}
