import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import SQLCipher
@testable import GeniusLocusKit

// GeometryNormalizationTests §11: a refused estate is left byte for byte unchanged.

extension GeometryNormalizationTests {
    // MARK: - §11 A refused estate is left byte for byte unchanged

    /// `prepare` reads the format stamp and decides refusal before any write.
    /// The fixture carries reserve=12, so geometry normalization would rewrite
    /// the file if it ran ahead of the refusal. Each stamp here is one the
    /// online path refuses: a historical 1.10 estate (offline upgrade
    /// required) and a future 9.9 estate (unsupported).
    @Test("A refused estate is left byte for byte unchanged",
          arguments: [EstateFormatVersion.v1_10, EstateFormatVersion(major: 9, minor: 9)])
    func refusedEstateIsLeftUnchanged(stamp: EstateFormatVersion) async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-refused-\(UUID().uuidString).sqlite3")
        let (kit, handle, storage) = try await makeGeometryEstate(at: url, rowCount: 3)
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        #expect(try readReserveBytes(at: url) == 12, "fixture must carry reserve=12 before prepare()")

        let before = estateBytes(at: url)
        await #expect(throws: GLKMigrationCatalogError.self) {
            _ = try await GLKMigrationCatalog.prepare(
                kit: kit, handle: handle, now: now)
        }
        let after = estateBytes(at: url)

        for suffix in ["", "-wal"] {
            #expect(after[suffix] == before[suffix],
                    "estate.sqlite\(suffix) changed although prepare() refused the \(stamp) estate")
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == stamp)
    }
}
