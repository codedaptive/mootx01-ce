import Foundation
import Testing
@testable import GeniusLocusKit

extension EstateCatalogTests {

    static let pickInstallTreeHomeTable: [(name: String, home: String?, sandboxed: Bool, expected: String)] = [
        ("unset", nil, false, "/passwd/home"),
        ("empty", "", false, "/passwd/home"),
        ("relative", "relhome", false, "/passwd/home"),
        ("absolute", "/env/home", false, "/env/home"),
        ("absolute combining mark", "/\u{0301}home", false, "/\u{0301}home"),
        ("sandboxed absolute", "/env/home", true, "/passwd/home"),
    ]

    @Test(arguments: pickInstallTreeHomeTable)
    func pickInstallTreeHomeRows(row: (name: String, home: String?, sandboxed: Bool, expected: String)) {
        let picked = EstateCatalog.pickInstallTreeHome(
            environmentHome: row.home, sandboxed: row.sandboxed, platformHome: "/passwd/home")
        #expect(picked?.path == row.expected, "\(row.name)")
    }

    static let isAbsolutePathTable: [(path: String, expected: Bool)] = [
        ("/env/home", true),
        ("/\u{0301}home", true),
        ("relhome", false),
        ("", false),
        ("C:\\Users\\moot", false),
    ]

    @Test(arguments: isAbsolutePathTable)
    func isAbsolutePathRows(row: (path: String, expected: Bool)) {
        #expect(EstateCatalog.isAbsolutePath(row.path) == row.expected, "\(row.path)")
    }

    static let installTreeTable: [(home: String, lastComponent: String?)] = [
        ("/home/moot", ".mootx01"),
        ("/\u{0301}home/moot", ".mootx01"),
        ("relhome", nil),
    ]

    @Test(arguments: installTreeTable)
    func installTreeRows(row: (home: String, lastComponent: String?)) {
        let tree = EstateCatalog.installTree(home: URL(fileURLWithPath: row.home, isDirectory: true))
        #expect(tree?.lastPathComponent == row.lastComponent, "\(row.home)")
    }

    static let absoluteTextTable: [(path: String, expected: String)] = [
        ("/env/x", "/env/x"),
        ("/\u{0301}x", "/\u{0301}x"),
    ]

    @Test(arguments: absoluteTextTable)
    func absoluteTextRows(row: (path: String, expected: String)) {
        #expect(EstateCatalog.absoluteText(URL(fileURLWithPath: row.path)) == row.expected, "\(row.path)")
    }
}
