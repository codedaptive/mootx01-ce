import Foundation
import Testing
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Arctic model-directory resolution", .scratchDirectory)
struct ArcticModelDirectoryResolverTests {
    private func temporaryDirectory(_ label: String) throws -> URL {
        let directory = TestScratch.directory
            .appendingPathComponent("\(label)-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    private func writeArcticModelDirectory(_ modelDirectory: URL) throws {
        let compiledModel = modelDirectory
            .appendingPathComponent("ArcticEmbedS.aimodel", isDirectory: true)
        try FileManager.default.createDirectory(at: compiledModel, withIntermediateDirectories: true)
        let fixtureDirectory = try #require(
            Bundle.module.resourceURL?.appendingPathComponent(
                "minilm-l6-v2-w60", isDirectory: true))
        try FileManager.default.copyItem(
            at: fixtureDirectory.appendingPathComponent("vocab.txt"),
            to: modelDirectory.appendingPathComponent("vocab.txt"))
    }

    private func makeArcticResourceBundle(in root: URL) throws -> (Bundle, URL) {
        let bundleURL = root.appendingPathComponent("ArcticFixture.bundle", isDirectory: true)
        let resources = bundleURL
            .appendingPathComponent("Contents", isDirectory: true)
            .appendingPathComponent("Resources", isDirectory: true)
        let modelDirectory = resources
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(modelDirectory)
        let info: [String: Any] = [
            "CFBundleIdentifier": "com.mootx01.tests.ArcticFixture",
            "CFBundleName": "ArcticFixture",
            "CFBundlePackageType": "BNDL",
            "CFBundleVersion": "1",
        ]
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: info, format: .xml, options: 0)
        try infoData.write(to: bundleURL.appendingPathComponent("Contents/Info.plist"))
        return (try #require(Bundle(url: bundleURL)), modelDirectory)
    }

    @Test("active Arctic seed resolves from the configured slot")
    func seededArcticConfiguredSlotResolves() throws {
        #expect(EncoderModelSeed.modelID == "arctic-embed-s-w60")
        let dataDirectory = try temporaryDirectory("arctic-resolver")
        defer { try? FileManager.default.removeItem(at: dataDirectory) }
        let modelDirectory = dataDirectory
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(modelDirectory)

        let resolved = ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: dataDirectory,
            bundle: .main)
        #expect(resolved == modelDirectory)
    }

    @Test("active Arctic seed resolves from a normal resource bundle")
    func seededArcticBundleSlotResolves() throws {
        let root = try temporaryDirectory("arctic-bundle-resolver")
        defer { try? FileManager.default.removeItem(at: root) }
        let (bundle, modelDirectory) = try makeArcticResourceBundle(in: root)

        let resolved = ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: root.appendingPathComponent("empty-data", isDirectory: true),
            bundle: bundle)
        #expect(resolved?.resolvingSymlinksInPath() == modelDirectory.resolvingSymlinksInPath())
    }

    @Test("configured slot takes precedence over a valid bundle")
    func seededArcticConfiguredPrecedesBundle() throws {
        let root = try temporaryDirectory("arctic-precedence")
        defer { try? FileManager.default.removeItem(at: root) }
        let (bundle, _) = try makeArcticResourceBundle(in: root)
        let dataDirectory = root.appendingPathComponent("data", isDirectory: true)
        let configured = dataDirectory
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(configured)

        let resolved = ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: dataDirectory,
            bundle: bundle)
        #expect(resolved == configured)
    }

    // MARK: - Installed share (§7.5 slot 3)

    /// Produces a fake binary at <root>/bin/mootx01 and populates the installed
    /// share at <root>/share/mootx01/models/<modelID>. Returns the binary's URL
    /// so it can be passed as `executableURL` to the resolver.
    private func makeShareLayout(in root: URL) throws -> URL {
        let binDir = root.appendingPathComponent("bin", isDirectory: true)
        try FileManager.default.createDirectory(at: binDir, withIntermediateDirectories: true)
        // Create a placeholder "binary" so the URL resolves to an actual file.
        let exeURL = binDir.appendingPathComponent("mootx01")
        FileManager.default.createFile(atPath: exeURL.path, contents: Data("placeholder".utf8))
        let modelDir = root
            .appendingPathComponent("share", isDirectory: true)
            .appendingPathComponent("mootx01", isDirectory: true)
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(modelDir)
        return exeURL
    }

    @Test("active Arctic seed resolves from the installed share")
    func seededArcticInstalledShareSlotResolves() throws {
        let root = try temporaryDirectory("arctic-share-slot")
        defer { try? FileManager.default.removeItem(at: root) }
        let exeURL = try makeShareLayout(in: root)

        let resolved = ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: root.appendingPathComponent("empty-data", isDirectory: true),
            bundle: Bundle(url: root)!,  // empty bundle — no bundle slot hit
            executableURL: exeURL)
        // Resolve symlinks so the comparison is canonical on the test runner.
        let expected = root
            .appendingPathComponent("share/mootx01/models")
            .appendingPathComponent(EncoderModelSeed.modelID)
            .resolvingSymlinksInPath()
        #expect(resolved?.resolvingSymlinksInPath() == expected)
    }

    @Test("configured slot takes precedence over the installed share")
    func seededArcticConfiguredPrecedesShareSlot() throws {
        let root = try temporaryDirectory("arctic-configured-vs-share")
        defer { try? FileManager.default.removeItem(at: root) }
        let exeURL = try makeShareLayout(in: root)
        let dataDirectory = root.appendingPathComponent("data", isDirectory: true)
        let configured = dataDirectory
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(configured)

        let resolved = ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: dataDirectory,
            bundle: Bundle(url: root)!,  // no bundle slot hit
            executableURL: exeURL)
        #expect(resolved == configured)
    }

    /// A fresh-install layout under a fixture home: the CLI at
    /// `.mootx01/bin/mootx01`, the daemon provider bundle beside it, and the
    /// span encoder installed in `.mootx01/share/mootx01/models`. Asked from
    /// the bundle's executable and from the CLI's, the resolver answers the
    /// installed copy.
    @Test("fresh install: the bundle and the CLI resolve the installed share")
    func freshInstallBundleAndCLIFindTheInstalledShare() throws {
        let home = try temporaryDirectory("arctic-fresh-install")
        defer { try? FileManager.default.removeItem(at: home) }
        let bin = home.appendingPathComponent(".mootx01/bin", isDirectory: true)
        let cli = bin.appendingPathComponent("mootx01")
        let bundleExe = bin.appendingPathComponent("Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider")
        for exe in [cli, bundleExe] {
            try FileManager.default.createDirectory(at: exe.deletingLastPathComponent(), withIntermediateDirectories: true)
            FileManager.default.createFile(atPath: exe.path, contents: Data("placeholder".utf8))
        }
        let installed = home.appendingPathComponent(".mootx01/share/mootx01/models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(installed)

        for exe in [bundleExe, cli] {
            let resolved = ModelDirectoryResolver.encoderModelDirectory(
                for: EncoderModelSeed.modelID,
                dataDirectory: home.appendingPathComponent("config", isDirectory: true),
                bundle: Bundle(url: home)!,  // no bundle resource
                executableURL: exe)
            #expect(resolved?.resolvingSymlinksInPath() == installed.resolvingSymlinksInPath(), "\(exe.path)")
        }
    }

    /// With no installed copy the model is missing, even when a valid copy sits
    /// inside the bundle at `Contents/share/mootx01/models/<id>`.
    @Test("no installed copy: missing, never a path inside the bundle")
    func noInstalledCopyIsMissingNeverTheBundleInterior() throws {
        let home = try temporaryDirectory("arctic-bundle-interior")
        defer { try? FileManager.default.removeItem(at: home) }
        let contents = home.appendingPathComponent(".mootx01/bin/Mootx01DaemonProvider.app/Contents", isDirectory: true)
        let bundleExe = contents.appendingPathComponent("MacOS/Mootx01DaemonProvider")
        try FileManager.default.createDirectory(at: bundleExe.deletingLastPathComponent(), withIntermediateDirectories: true)
        FileManager.default.createFile(atPath: bundleExe.path, contents: Data("placeholder".utf8))
        try writeArcticModelDirectory(contents.appendingPathComponent("share/mootx01/models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true))

        #expect(ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: home.appendingPathComponent("config", isDirectory: true),
            bundle: Bundle(url: home)!,
            executableURL: bundleExe) == nil)
    }

    @Test("active Arctic seed rejects a missing compiled model")
    func seededArcticMissingFileReturnsNil() throws {
        let dataDirectory = try temporaryDirectory("arctic-missing-file")
        defer { try? FileManager.default.removeItem(at: dataDirectory) }
        let modelDirectory = dataDirectory
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(modelDirectory)
        try FileManager.default.removeItem(
            at: modelDirectory.appendingPathComponent("ArcticEmbedS.aimodel"))

        #expect(ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: dataDirectory,
            bundle: .main) == nil)
    }

    @Test("active Arctic seed rejects a tokenizer hash mismatch")
    func seededArcticVocabMismatchReturnsNil() throws {
        let dataDirectory = try temporaryDirectory("arctic-bad-vocab")
        defer { try? FileManager.default.removeItem(at: dataDirectory) }
        let modelDirectory = dataDirectory
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent(EncoderModelSeed.modelID, isDirectory: true)
        try writeArcticModelDirectory(modelDirectory)
        try Data("wrong-vocab".utf8).write(
            to: modelDirectory.appendingPathComponent("vocab.txt"), options: .atomic)

        #expect(ModelDirectoryResolver.encoderModelDirectory(
            for: EncoderModelSeed.modelID,
            dataDirectory: dataDirectory,
            bundle: .main) == nil)
    }
}
