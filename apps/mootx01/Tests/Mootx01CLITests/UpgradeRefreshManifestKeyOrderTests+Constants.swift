#if os(macOS)
import Foundation
import PersistenceKitSchemaMigrations

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
    static let admission = mintSchemaUpgradeAdmission()
}
#endif
