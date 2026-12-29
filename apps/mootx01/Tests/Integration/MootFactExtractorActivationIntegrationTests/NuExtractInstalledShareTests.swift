import FactExtractionKit
import Foundation
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation

/// With nothing configured, NuExtract resolves only from the installed share:
/// the CLI and provider bundle ignore a bundle-only copy, and a copy in the
/// installed share resolves for both. With no copy at all, the builder
/// returns no extractor and logs it absent.
@Test("NuExtract absent or bundle-only resolves nothing, and with none the builder builds no extractor and logs it absent; an installed-share copy resolves for the CLI and the bundle",
      arguments: ["empty", "bundle", "installed"])
func nuExtractResolvesOnlyFromTheInstalledShare(_ layout: String) throws {
    let fm = FileManager.default
    let home = fm.temporaryDirectory.appendingPathComponent("nuextract-share-\(UUID().uuidString)", isDirectory: true)
    defer { try? fm.removeItem(at: home) }
    let bin = home.appendingPathComponent(".mootx01/bin", isDirectory: true)
    let contents = bin.appendingPathComponent("Mootx01DaemonProvider.app/Contents", isDirectory: true)
    let cli = bin.appendingPathComponent("mootx01")
    let bundleExe = contents.appendingPathComponent("MacOS/Mootx01DaemonProvider")
    for exe in [cli, bundleExe] {
        try fm.createDirectory(at: exe.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("x".utf8).write(to: exe)
    }
    func place(_ directory: URL) throws {
        try fm.createDirectory(at: directory.appendingPathComponent(FactExtractorBuilder.bundledCoreAIAssetName, isDirectory: true),
                               withIntermediateDirectories: true)
        try Data("{}".utf8).write(to: directory.appendingPathComponent(FactExtractorBuilder.bundledTokenizerName))
    }
    let settingsDirectory = home.appendingPathComponent("config", isDirectory: true)
    let settings = MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory)

    let installed = home.appendingPathComponent(".mootx01/share/mootx01/models/\(FactExtractorBuilder.bundledModelID)", isDirectory: true)
    if layout == "bundle" {
        try place(contents.appendingPathComponent("share/mootx01/models/\(FactExtractorBuilder.bundledModelID)", isDirectory: true))
    } else if layout == "installed" {
        try place(installed)
    }
    for exe in [bundleExe, cli] {
        let assets = FactExtractorBuilder.resolveNuExtractAssets(settings: settings, settingsDirectory: settingsDirectory,
                                                                 executableURL: exe)
        if layout == "installed" {
            let expected = installed.resolvingSymlinksInPath().appendingPathComponent(FactExtractorBuilder.bundledTokenizerName).path
            #expect(assets?.tokenizerURL.resolvingSymlinksInPath().path == expected, "\(exe.path)")
        } else {
            #expect(assets == nil, "\(exe.path)")
        }
        if layout == "empty" {
            var called = false
            var messages: [String] = []
            let extractor = FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
                settings: settings, settingsDirectory: settingsDirectory, executableURL: exe,
                appleAvailable: { true }, makeApple: { nil }, makeNuExtract: { _, _, _ in
                    called = true
                    throw FactExtractionError.unavailable("unexpected factory call")
                }, log: { messages.append($0) })
            #expect(extractor == nil)
            #expect(!called)
            #expect(messages == ["mootx01: NuExtract fact extractor is selected but no configured or bundled model is available"])
        }
    }
}
