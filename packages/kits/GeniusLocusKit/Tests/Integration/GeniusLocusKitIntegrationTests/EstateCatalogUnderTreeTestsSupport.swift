import Foundation
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogUnderTreeTests {

    func scratch() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("estate-catalog-\(UUID().uuidString)", isDirectory: true)
            .standardizedFileURL
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    func withConfiguration(_ body: (URL) throws -> Void) throws {
        let data = try scratch()
        defer { try? FileManager.default.removeItem(at: data) }
        try EstateCatalog.$scopedConfigurationDirectory.withValue(data) { try body(data) }
    }

    static let underTreeCaseFoldRefused: Bool = {
        #if os(macOS)
        true
        #else
        false
        #endif
    }()

    static let underTreeRows: [(path: String, refused: Bool)] = [
        (".mootx01/db", true),
        (".mootx01", true),
        (".mootx01/", true),
        (".mootx01-other/db", false),
        ("elsewhere/db", false),
        ("../outside/db", false),
        ("sub/nope/../../.mootx01/db", true),
        ("link/db", true),
        (".MOOTX01/db", underTreeCaseFoldRefused),
        ("link3/../db", true),
        ("dangleAbs/db", true),
        ("dangleRel/db", true),
        ("dangleOut/db", false),
        ("loop/db", false),
    ]

    func underTreeHome() throws -> URL {
        let home = try scratch()
        let manager = FileManager.default
        try manager.createDirectory(at: home.appendingPathComponent(".mootx01"), withIntermediateDirectories: true)
        try manager.createDirectory(at: home.appendingPathComponent("sub"), withIntermediateDirectories: true)
        try manager.createSymbolicLink(at: home.appendingPathComponent("link"),
                                       withDestinationURL: home.appendingPathComponent(".mootx01"))
        try manager.createDirectory(at: home.appendingPathComponent(".mootx01/sub"), withIntermediateDirectories: true)
        try manager.createSymbolicLink(at: home.appendingPathComponent("link3"),
                                       withDestinationURL: home.appendingPathComponent(".mootx01/sub"))
        try manager.createSymbolicLink(atPath: home.appendingPathComponent("dangleAbs").path,
                                       withDestinationPath: home.appendingPathComponent(".mootx01/absentA").path)
        try manager.createSymbolicLink(atPath: home.appendingPathComponent("dangleRel").path,
                                       withDestinationPath: ".mootx01/absentR")
        try manager.createSymbolicLink(atPath: home.appendingPathComponent("dangleOut").path,
                                       withDestinationPath: home.appendingPathComponent("elsewhere-absent").path)
        try manager.createSymbolicLink(atPath: home.appendingPathComponent("loop").path, withDestinationPath: "loop")
        return home
    }

    func expectInsideInstallTree(_ error: EstateCatalogError?, path: URL, home: URL) {
        guard case .insideInstallTree(let refusedPath, let tree)? = error else {
            Issue.record("\(String(describing: error))")
            return
        }
        #expect(refusedPath.path == path.path)
        #expect(tree.path == home.appendingPathComponent(".mootx01").path)
    }
}
