#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.DbRefusalExitCodeTests {
    @Test("create and register refuse a path inside the install tree before any write, and go through outside it",
          arguments: ["create", "register"], [true, false])
    func insideInstallTreeRefused(_ verb: String, inside: Bool) async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let treeHome = try InstallTreeScratchHome()
        defer { treeHome.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a \(verb)")
        let value: String
        if inside {
            value = treeHome.tree + "/est/\(verb)"
        } else if verb == "create" {
            value = verb
        } else {
            value = scratch.directory("elsewhere/\(verb)").path
            try Self.writeValidPlaintextManifest(named: verb, in: URL(fileURLWithPath: value, isDirectory: true))
        }
        var thrown: (any Error)?

        if verb == "create" {
            do {
                try EstateCatalog.$scopedInstallTreeHome.withValue(treeHome.home) {
                    _ = try DbCreateCommand.performCreate(
                        value: value, noEncrypt: true, now: Self.now,
                        provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
                }
            } catch { thrown = error }
        } else {
            thrown = await EstateCatalog.$scopedInstallTreeHome.withValue(treeHome.home) {
                await Self.thrownByRun(["db", "register", value])
            }
        }

        guard inside else {
            #expect(thrown == nil, "a path outside the install tree goes through")
            #expect(try EstateCatalog.load().record(named: verb) != nil, "the name is registered")
            return
        }
        let error = try #require(thrown, "a path inside the install tree must be refused")
        #expect(error as? DbRefusal == DbRefusal(
            "refused: \(value) is inside \(treeHome.tree), which uninstall removes; choose a path outside it"))
        #expect(Mootx01.exitCode(for: error) == .failure)
        #expect(!FileManager.default.fileExists(atPath: value), "nothing is written at the estate path")
        #expect(try EstateCatalog.load().record(named: verb) == nil, "the name is not registered")
    }
}
#endif
