import Foundation
import MootInstallerCore
import Mootx01TestSupport
import Testing
@testable import mootx01

/// RequiredModelStepTests' setup: the fixture package and its tarball, and
/// the temporary-directory and file-writing helpers it is built with.
extension RequiredModelStepTests {
    struct RecallCase: CustomTestStringConvertible, Sendable {
        let name: String
        let initial: String?
        let expected: String
        let checkBoolean: Bool
        var expectedOutput: String? = nil
        var unchanged: Bool = false
        var testDescription: String { name }
    }

    /// A package of one plain file and one directory, its release tarball, and
    /// a stub fetch that copies the tarball and counts its calls.
    struct Fixture {
        static let files = ["vocab.txt": "[PAD]\n[UNK]\n", "Demo.aimodel/main.mlirb": "weights", "Demo.aimodel/metadata.json": "{}"]
        let root: URL
        let models: URL
        let tarball: URL
        let package: RequiredModels.Package
        let counter = Counter()
        var fetches: [URL] { counter.urls }

        final class Counter: @unchecked Sendable {
            private let lock = NSLock()
            private var seen: [URL] = []
            var urls: [URL] { lock.withLock { seen } }
            func add(_ url: URL) { lock.withLock { seen.append(url) } }
        }

        init() throws {
            try self.init(id: "demo-model", platform: "apple", releaseTag: "models-demo", asset: "demo-model.tar.gz",
                          files: Self.files, pins: [("Demo.aimodel", true), ("vocab.txt", false)])
        }

        init(id: String, platform: String, releaseTag: String, asset: String, files: [String: String],
             pins: [(path: String, isDirectory: Bool)]) throws {
            let root = try RequiredModelStepTests.temporaryDirectory()
            do {
                let models = root.appendingPathComponent("prefix/share/mootx01/models", isDirectory: true)
                let source = root.appendingPathComponent("asset", isDirectory: true)
                let packageDirectory = source.appendingPathComponent(id, isDirectory: true)
                try RequiredModelStepTests.write(files, into: packageDirectory)
                let tarball = root.appendingPathComponent(asset)
                let tar = Process()
                tar.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
                tar.arguments = ["-czf", tarball.path, "-C", source.path, id]
                try tar.run(); tar.waitForExitByPollingIsRunning()
                let package = RequiredModels.Package(
                    id: id, platform: platform, releaseTag: releaseTag, asset: asset,
                    sha256: try ReleaseDownloader.sha256Hex(fileURL: tarball),
                    pins: try pins.map { pin in
                        let url = packageDirectory.appendingPathComponent(pin.path)
                        let digest = try pin.isDirectory ? RequiredModels.directoryDigest(url) : ReleaseDownloader.sha256Hex(fileURL: url)
                        return RequiredModels.Pin(path: pin.path, sha256: digest, isDirectory: pin.isDirectory)
                    })
                self.root = root
                self.models = models
                self.tarball = tarball
                self.package = package
            } catch {
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }

        struct GitHub: GitHubAccess {
            func ghAuthToken() async -> String? { "fixture-token" }
            func environmentValue(_ name: String) -> String? { nil }
            func send(_ url: URL, accept: String, token: String) async throws -> GitHubAPIResponse {
                GitHubAPIResponse(status: 404, location: nil, body: Data())
            }
        }

        func installer(payloads: [URL], repo: String = "example/repo", lacking: Set<String> = []) -> RequiredModels {
            let tarball = self.tarball, counter = self.counter
            return RequiredModels(modelsDirectory: models, payloadDirectories: payloads, repo: repo,
                                  github: GitHub()) { url, destination, _ in
                counter.add(url)
                if lacking.contains(where: { url.absoluteString.hasPrefix("https://github.com/\($0)/") }) {
                    throw ModelInstallError("the tarball could not be fetched: the server answered 404", httpStatus: 404)
                }
                try FileManager.default.copyItem(at: tarball, to: destination)
            }
        }

        func remove() { try? FileManager.default.removeItem(at: root) }
    }

    static func temporaryDirectory() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("install-convergence-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    static func write(_ files: [String: String], into directory: URL) throws {
        for (path, text) in files {
            let url = directory.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data(text.utf8).write(to: url)
        }
    }
}
