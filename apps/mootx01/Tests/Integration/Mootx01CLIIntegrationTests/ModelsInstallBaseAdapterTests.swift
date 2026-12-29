#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CryptoKit
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import MootInstallerCore
import Testing
@testable import mootx01

@Suite("models install base and adapter", .sharesProcessEnvironment)
struct ModelsInstallBaseAdapterTests {
    @Test("Install base and adapter packages from a local manifest", arguments: [
        "lora-base-coreai", "contact-v1-coreai", "contact-v1-wrong", "--defaults", "lora-base-onnx",
    ])
    func installBaseAndAdapter(id: String) async throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("models-lora-\(UUID().uuidString)")
            .resolvingSymlinksInPath()
        let estate = root.appendingPathComponent("estate")
        try fm.createDirectory(at: estate, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let config = estate.appendingPathComponent("config.json")
        try Data("{}".utf8).write(to: config)
        let before = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: config)) as? [String: Any])
        #expect(before["fact_extraction"] == nil)

        let tensor = try LoRAFixtureWriter.tensorFile()
        let digest = SHA256.hash(data: tensor).map { String(format: "%02x", $0) }.joined()
        let baseWeights = "lora-base@\(LoRAFixtureWriter.checkpoint)"
        let adapterWeights = "contact-v1@\(digest)"
        let base = try ModelsCommandTests.Setup.tarball([
            ("base-manifest.json", LoRAFixtureWriter.baseManifest()),
        ], in: root, name: "base")
        let adapter = try ModelsCommandTests.Setup.tarball([
            ("adapter-manifest.json", LoRAFixtureWriter.adapterManifest(id: "contact-v1")),
            ("adapter.safetensors", tensor),
        ], in: root, name: "adapter")
        let baseSHA = try ReleaseDownloader.sha256Hex(fileURL: base.0)
        let adapterSHA = try ReleaseDownloader.sha256Hex(fileURL: adapter.0)
        let defaults = id == "--defaults"
        var specs: [(String, String, String, URL, String, String, [[String: Any]])] = [
            ("lora-base-coreai", "base", "coreai", base.0, baseSHA, baseWeights, base.1),
            ("lora-base-onnx", "base", "onnx", base.0, baseSHA, baseWeights, base.1),
            ("contact-v1-coreai", "adapter", "coreai", adapter.0, adapterSHA, adapterWeights, adapter.1),
        ]
        if defaults {
            specs.append(("contact-v2-coreai", "adapter", "coreai", adapter.0, adapterSHA, adapterWeights, adapter.1))
        } else {
            specs.append(("contact-v1-onnx", "adapter", "onnx", adapter.0, adapterSHA, adapterWeights, adapter.1))
            specs.append(("contact-v1-wrong", "adapter", "coreai", adapter.0, adapterSHA,
                          "contact-v1@" + String(repeating: "0", count: 64), adapter.1))
        }
        let packages: [[String: Any]] = specs.map { entry in
            var object: [String: Any] = ["id": entry.0, "kind": entry.1, "runtime": entry.2,
                "url": entry.3.absoluteString, "sha256": entry.4, "weights_id": entry.5, "files": entry.6]
            if defaults { object["default"] = true }
            return object
        }
        let manifest = root.appendingPathComponent("models.json")
        try JSONSerialization.data(withJSONObject: ["schema_version": 1, "packages": packages]).write(to: manifest)
        let command = try ModelsInstallCommand.parse([id, "--manifest", manifest.path, "--db", estate.path])
        var lines: [String] = []
        var exit: ExitCode?
        do { try await command.run(errorLine: { lines.append($0) }) }
        catch let code as ExitCode { exit = code }
        let models = estate.appendingPathComponent("models")
        if id == "contact-v1-wrong" || id == "lora-base-onnx" {
            #expect(exit == ExitCode.failure)
            #expect(!fm.fileExists(atPath: models.appendingPathComponent(id).path))
            return
        }
        #expect(exit == nil)
        #expect(lines.isEmpty)
        for (packageID, kind, weightsID) in [
            ("lora-base-coreai", "base", baseWeights),
            ("contact-v1-coreai", "adapter", adapterWeights),
            ("contact-v2-coreai", "adapter", adapterWeights),
        ] where defaults || packageID == id {
            let record = try #require(try InstalledModelPackage.read(directory: models.appendingPathComponent(packageID)))
            #expect(record.id == packageID)
            #expect(record.kind == kind)
            #expect(record.weightsID == weightsID)
        }
        #expect(!fm.fileExists(atPath: models.appendingPathComponent("lora-base-onnx").path))
        let after = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: config)) as? [String: Any])
        #expect(after["fact_extraction"] == nil)
    }
}
#endif
