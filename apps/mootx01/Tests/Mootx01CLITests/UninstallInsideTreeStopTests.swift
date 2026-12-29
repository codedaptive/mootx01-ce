#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("uninstall stops on a registered estate inside the install tree")
struct UninstallInsideTreeStopTests {
    enum Row: String, CaseIterable, Sendable {
        case estatesInsideTree, estateOutsideTree, unreadableCatalog, missingCatalog
    }

    @Test("the stop text, or nil to go on", arguments: Row.allCases)
    func insideTreeRefusal(_ row: Row) throws {
        let scratch = try InstallTreeScratchHome()
        defer { scratch.tearDown() }
        let configuration = scratch.directory("config")
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        let catalogPath = configuration.path + "/estatecatalog.json"
        let tree = scratch.tree

        try EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                func refusal() -> String? {
                    UninstallCommand.insideTreeRefusal(
                        catalogURL: EstateCatalog.catalogURL,
                        configurationDirectory: configuration,
                        load: EstateCatalog.load)
                }

                switch row {
                case .estatesInsideTree:
                    _ = try EstateCatalog.create()
                    try Self.register("work", at: URL(fileURLWithPath: tree + "/est/work"), files: ["estate.sqlite", "db.key"])
                    try Self.register("notes", at: URL(fileURLWithPath: tree + "/est/notes"), files: ["estate.sqlite"])
                    let listed = URL(fileURLWithPath: tree).standardizedFileURL.path
                    #expect(refusal() == """
                        refused: uninstall removes \(tree), and these registered estates have files inside it:
                          work: \(listed)/est/work/db.key
                          work: \(listed)/est/work/estate.sqlite
                          notes: \(listed)/est/notes/estate.sqlite
                        Move each estate's folder outside \(tree) and register it at its new path, or delete it with `mootx01 db delete <name>`; then run uninstall again. Nothing was removed.
                        """)
                case .estateOutsideTree:
                    _ = try EstateCatalog.create()
                    try Self.register("work", at: scratch.directory("elsewhere/work"), files: ["estate.sqlite", "db.key"])
                    #expect(refusal() == nil)
                case .unreadableCatalog:
                    try Data([0xFF, 0x00, 0x7B]).write(to: URL(fileURLWithPath: catalogPath))
                    let stop = UninstallCommand.insideTreeRefusal(
                        catalogURL: EstateCatalog.catalogURL,
                        configurationDirectory: configuration,
                        load: { throw EstateCatalogError.unreadableCatalog(
                            url: URL(fileURLWithPath: catalogPath), detail: "not valid JSON") })
                    #expect(stop == "refused: cannot read the estate catalog \(catalogPath): not valid JSON. Nothing was removed.")
                case .missingCatalog:
                    #expect(refusal() == nil)
                    #expect(!FileManager.default.fileExists(atPath: catalogPath))
                }
            }
        }
    }

    @Test("a full uninstall stops before acting; a targeted one goes on", arguments: [["--yes"], ["--target", ""]])
    func run(_ arguments: [String]) async throws {
        let scratch = try InstallTreeScratchHome()
        defer { scratch.tearDown() }
        let configuration = scratch.directory("config")
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        let estate = URL(fileURLWithPath: scratch.tree + "/est/work", isDirectory: true)
        let files = ["estate.sqlite", "db.key"].map { estate.path + "/" + $0 }

        try await EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            try #require(EstateCatalog.catalogURL.path.hasPrefix(scratch.root.path + "/"))
            _ = try EstateCatalog.create()
            try Self.register("work", at: estate, files: ["estate.sqlite", "db.key"])
            try await EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                try #require(UninstallCommand.insideTreeRefusal(
                    catalogURL: EstateCatalog.catalogURL,
                    configurationDirectory: configuration,
                    load: EstateCatalog.load) != nil, "the stop must fire before uninstall runs")
                let command = try UninstallCommand.parse(arguments)
                if arguments == ["--yes"] {
                    await #expect(throws: ExitCode.failure) { try await command.run() }
                } else {
                    try await command.run()
                }
            }
        }
        for file in files {
            #expect(FileManager.default.fileExists(atPath: file), "\(file) is kept")
        }
    }

    static func register(_ name: String, at directory: URL, files: [String]) throws {
        var catalog = try EstateCatalog.load()
        try EstateCatalog.$scopedInstallTreeHome.withValue(nil) {
            try catalog.register(name: name, directory: directory)
        }
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        for file in files {
            try Data("x".utf8).write(to: directory.appendingPathComponent(file))
        }
    }
}
#endif
