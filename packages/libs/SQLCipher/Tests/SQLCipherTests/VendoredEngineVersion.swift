import Foundation

struct VendoredEngineVersion: Equatable, Sendable {
    let sqliteVersion: String
    let sqliteVersionNumber: Int32
    let cipherVersion: String

    static func load() throws -> VendoredEngineVersion {
        let sources = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Sources/SQLCipher", isDirectory: true)
        let header = sources.appendingPathComponent("include/sqlite3.h")
        let amalgamation = sources.appendingPathComponent("sqlite3.c")
        return try VendoredEngineVersion(
            header: String(contentsOf: header, encoding: .utf8),
            headerPath: header.path,
            amalgamation: String(contentsOf: amalgamation, encoding: .utf8),
            amalgamationPath: amalgamation.path
        )
    }
}
