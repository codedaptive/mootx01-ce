import Foundation
import Testing
@testable import GeniusLocusKit

extension EstateCatalogUnderTreeTests {

    @Test(arguments: ["absolute link target", "existing marked component"])
    func refuseInsideInstallTreeScalarSeparator(row: String) throws {
        try withConfiguration { data in
            let home = data.appendingPathComponent("home", isDirectory: true)
            let tree = home.appendingPathComponent(".mootx01", isDirectory: true)
            try FileManager.default.createDirectory(at: tree, withIntermediateDirectories: true)
            try FileManager.default.createDirectory(at: home.appendingPathComponent("\u{0301}d"), withIntermediateDirectories: true)
            let link = tree.appendingPathComponent("link")
            try FileManager.default.createSymbolicLink(atPath: link.path, withDestinationPath: "/\u{0301}outside-\(UUID().uuidString)")
            let value = row == "absolute link target"
                ? link.path + "/db"
                : home.path + "/\u{0301}d/nope/../../.mootx01/z"
            var refused = false
            do {
                try EstateCatalog.refuseInsideInstallTree(URL(fileURLWithPath: value), home: home)
            } catch EstateCatalogError.insideInstallTree {
                refused = true
            }
            #expect(refused == (row == "existing marked component"), "\(row)")
        }
    }

    @Test func loadKeepsScalarSeparatorDefaultLocation() throws {
        try withConfiguration { _ in
            let marked = """
            {"version": 1, "defaultLocation": "/\u{0301}estates", "estates": [{"name": "default", "path": "/x"}]}
            """
            try marked.write(to: EstateCatalog.catalogURL, atomically: true, encoding: .utf8)
            #expect((try? EstateCatalog.load())?.defaultLocation.path == "/\u{0301}estates")
        }
    }
}
