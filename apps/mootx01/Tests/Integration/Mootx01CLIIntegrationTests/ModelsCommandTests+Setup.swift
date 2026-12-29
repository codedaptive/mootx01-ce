// ModelsCommandTests+Setup.swift
//
// ModelsCommandTests' setup: the fixture weights ID, and one placeholder package, its tarball
// and manifest entry, in a temporary settings folder.

#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CryptoKit
import Foundation
import ModelRuntimeKit
import MootInstallerCore
@testable import Mootx01TestSupport
import Testing
@testable import mootx01
import FactExtractionKit
import GeniusLocusKit
import MootFactExtractorActivation

extension ModelsCommandTests {
    static let weights = ModelsManifestFixture.weights

    final class Setup {
        let root: URL, settings: URL
        var entry: ModelsManifest.Entry
        var models: URL { settings.appendingPathComponent("models") }
        var target: URL { models.appendingPathComponent("kgf-tiny-q4", isDirectory: true) }
        /// The installer, its compiled-cache clear pointed at this setup's own directory, never the user's cache.
        var installer: ModelPackageInstaller {
            ModelsCommand.installer(settingsDirectory: settings,
                                    compiledCacheRoot: root.appendingPathComponent("coreai-cache"))
        }

        init(_ files: [(String, Data)], archive: String? = nil, weights: String = ModelsCommandTests.weights) throws {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("models-\(UUID().uuidString)")
                .resolvingSymlinksInPath()
            // A class whose initializer throws before every stored property is set
            // does not run deinit, so a failure in the setup below removes the
            // directory here instead.
            do {
                let settings = root.appendingPathComponent("settings")
                try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
                try Data(#"{"daemon":{"stats_store":"/kept"},"fact_extraction":{"provider":"tiny"}}"#.utf8)
                    .write(to: settings.appendingPathComponent("config.json"))
                let (tarball, pins) = try Setup.tarball(files, in: root, name: "pkg")
                let manifest = try ModelsManifest(data: Setup.manifest(tarball: tarball,
                    archive: archive ?? (try ReleaseDownloader.sha256Hex(fileURL: tarball)), pins: pins, weights: weights))
                self.root = root
                self.settings = settings
                entry = manifest.packages[0]
            } catch {
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }
        deinit { try? FileManager.default.removeItem(at: root) }

        static func tarball(_ files: [(String, Data)], in root: URL, name: String) throws -> (URL, [[String: Any]]) {
            let source = root.appendingPathComponent("\(name)-source")
            for (path, data) in files {
                let url = source.appendingPathComponent(path)
                try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
                try data.write(to: url)
            }
            let tarball = root.appendingPathComponent("\(name).tar.gz")
            try Setup.tar(["-czf", tarball.path, "-C", source.path, "."])
            return (tarball, files.map { ["path": $0.0, "sha256": ModelsCommandTests.sha($0.1), "bytes": $0.1.count] })
        }

        static func tar(_ arguments: [String]) throws {
            let tar = Process()
            tar.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
            tar.arguments = arguments
            try tar.run(); tar.waitForExitByPollingIsRunning()
            #expect(tar.terminationStatus == 0)
        }

        static func manifest(tarball: URL, archive: String, pins: [[String: Any]], weights: String) throws -> Data {
            try JSONSerialization.data(withJSONObject: ["schema_version": 1, "packages": [[
                "id": "kgf-tiny-q4", "kind": "extractor", "runtime": "coreai", "url": tarball.absoluteString,
                "sha256": archive, "weights_id": weights, "files": pins, "default": true]]])
        }

        func config() throws -> [String: Any] {
            try JSONSerialization.jsonObject(with: Data(contentsOf: settings.appendingPathComponent("config.json"))) as! [String: Any]
        }

        func leftovers() -> [String] {
            ((try? FileManager.default.contentsOfDirectory(atPath: models.path)) ?? []).filter { $0.hasPrefix(".") }
        }
    }
}
#endif
