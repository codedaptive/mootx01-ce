#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.InstallStaleDeclarationKeyOrderTests {
    @Test("an estate inside the install tree is refused before its key or manifest; one outside goes through",
          arguments: [true, false])
    func anEstateInsideTheInstallTreeIsRefusedFirst(inside: Bool) throws {
        let treeHome = try InstallTreeScratchHome()
        defer { treeHome.tearDown() }
        let directory = inside ? treeHome.tree + "/est/work" : treeHome.directory("elsewhere/work").path
        let record = EstateRecord(name: "work", directory: URL(fileURLWithPath: directory, isDirectory: true), kind: .registered)
        let store = StaleDeclarationKeyStore()
        var refreshCalls = 0

        let provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = inside ? { try store.provide($0) } : nil
        func clear() throws {
            try EstateCatalog.$scopedInstallTreeHome.withValue(treeHome.home) {
                try InstallCommand.clearStalePlaintextDeclaration(
                    estate: record, now: Self.now, provideKey: provideKey,
                    refreshManifest: { _, _ in refreshCalls += 1 })
            }
        }

        guard inside else {
            try clear()
            #expect(refreshCalls == 1)
            return
        }
        let error = #expect(throws: EstateCatalogError.self) { try clear() }

        #expect(error?.description
            == "refused: \(directory) is inside \(treeHome.tree), which uninstall removes; choose a path outside it")
        #expect(store.provisionCalls.isEmpty)
        #expect(refreshCalls == 0)
        #expect(!FileManager.default.fileExists(atPath: directory))
    }
}
#endif
