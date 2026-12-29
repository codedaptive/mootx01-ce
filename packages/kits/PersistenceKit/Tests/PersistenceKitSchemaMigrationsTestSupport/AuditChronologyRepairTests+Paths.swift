import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {

    static func copyHistoricalFixture(_ variant: String, to url: URL) throws {
        try FileManager.default.copyItem(at: conformanceURL(variant), to: url)
    }

    static func conformanceURL(_ variant: String) throws -> URL {
        try #require(Bundle.module.resourceURL)
            .appendingPathComponent("Conformance", isDirectory: true)
            .appendingPathComponent("historical_\(variant).flat.sqlite")
    }
}
