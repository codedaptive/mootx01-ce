import Foundation
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

@Suite("EstateCatalog under tree")
struct EstateCatalogUnderTreeTests {

    @Test(arguments: underTreeRows)
    func refuseInsideInstallTreeUnderTree(row: (path: String, refused: Bool)) throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let path = URL(fileURLWithPath: home.path + "/" + row.path)
        var refused = false
        do throws(EstateCatalogError) {
            try EstateCatalog.refuseInsideInstallTree(path, home: home)
        } catch {
            guard case .insideInstallTree = error else { throw error }
            refused = true
        }
        #expect(refused == row.refused, "\(row.path)")
        #expect(throws: Never.self) { try EstateCatalog.refuseInsideInstallTree(path, home: nil) }
    }

    static let publicEntryRows: [(path: String, refused: Bool)] = [
        (".mootx01/db", true),
        (".mootx01", true),
        ("elsewhere/db", false),
    ]

    @Test(arguments: publicEntryRows)
    func refuseInsideInstallTreePublicEntry(row: (path: String, refused: Bool)) throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let path = URL(fileURLWithPath: home.path + "/" + row.path)
        let refusal = EstateCatalog.$scopedInstallTreeHome.withValue(home) { () -> EstateCatalogError? in
            do throws(EstateCatalogError) {
                try EstateCatalog.refuseInsideInstallTree(path)
                return nil
            } catch {
                return error
            }
        }
        guard row.refused else {
            #expect(refusal == nil, "\(row.path)")
            return
        }
        guard case .insideInstallTree(let refusedPath, let tree) = refusal else {
            Issue.record("\(row.path): \(String(describing: refusal))")
            return
        }
        #expect(refusedPath.path == home.appendingPathComponent(row.path).path)
        #expect(tree.path == home.appendingPathComponent(".mootx01").path)
    }

    @Test func refusalTextUnderTree() throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let path = URL(fileURLWithPath: home.path + "/sub/../.mootx01/./a/../db/")
        let error = #expect(throws: EstateCatalogError.self) {
            try EstateCatalog.refuseInsideInstallTree(path, home: home)
        }
        #expect(error?.description == "refused: \(home.appendingPathComponent(".mootx01/db").path) is inside \(home.appendingPathComponent(".mootx01").path), which uninstall removes; choose a path outside it")
    }

    @Test func installTreeMatchesRefusalTree() throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let path = URL(fileURLWithPath: home.path + "/.mootx01/estates/x")
        let (tree, refusal) = EstateCatalog.$scopedInstallTreeHome.withValue(home) { () -> (URL?, EstateCatalogError?) in
            do throws(EstateCatalogError) {
                try EstateCatalog.refuseInsideInstallTree(path)
                return (EstateCatalog.installTree(), nil)
            } catch {
                return (EstateCatalog.installTree(), error)
            }
        }
        #expect(tree?.path == home.appendingPathComponent(".mootx01").path)
        guard case .insideInstallTree(_, let refusedTree) = refusal else {
            Issue.record("\(String(describing: refusal))")
            return
        }
        #expect(refusedTree == tree)
    }

    @Test func registerUnderTree() throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        try EstateCatalog.$scopedInstallTreeHome.withValue(home) {
            try withConfiguration { _ in
                var catalog = try EstateCatalog.create()
                let bytes = try Data(contentsOf: EstateCatalog.catalogURL)
                let inside = home.appendingPathComponent(".mootx01/research", isDirectory: true)
                let error = #expect(throws: EstateCatalogError.self) {
                    try catalog.register(name: "research", directory: inside)
                }
                expectInsideInstallTree(error, path: inside, home: home)
                #expect(try Data(contentsOf: EstateCatalog.catalogURL) == bytes)
                #expect(catalog.record(named: "research") == nil)
                #expect(!FileManager.default.fileExists(atPath: inside.path))

                let outside = home.appendingPathComponent("estates/research", isDirectory: true)
                try catalog.register(name: "research", directory: outside)
                #expect(try EstateCatalog.load().record(named: "research")?.directory.path == outside.path)
            }
        }
    }

    @Test func relocateUnderTree() throws {
        let home = try underTreeHome()
        defer { try? FileManager.default.removeItem(at: home) }
        try EstateCatalog.$scopedInstallTreeHome.withValue(home) {
            try withConfiguration { _ in
                var catalog = try EstateCatalog.create()
                let outside = home.appendingPathComponent("estates/research", isDirectory: true)
                try catalog.register(name: "research", directory: outside)
                let bytes = try Data(contentsOf: EstateCatalog.catalogURL)
                let inside = home.appendingPathComponent(".mootx01/moved", isDirectory: true)
                let error = #expect(throws: EstateCatalogError.self) {
                    try catalog.relocate(name: "research", to: inside)
                }
                expectInsideInstallTree(error, path: inside, home: home)
                #expect(try Data(contentsOf: EstateCatalog.catalogURL) == bytes)
                #expect(catalog.record(named: "research")?.directory.path == outside.path)
                #expect(!FileManager.default.fileExists(atPath: inside.path))
            }
        }
    }
}
