@testable import LocusKitSchemaMigrations
import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("KGFactIdentityBackfillTests", .scratchDirectory)
struct KGFactIdentityBackfillTests {


    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-kgbackfill-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    static let nullResolver: @Sendable (String) -> UUID = { _ in
        UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
    }

    static let palaceLineage = UUID(uuidString: "AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE")!

    static let palaceResolver: @Sendable (String) -> UUID = { key in
        key == "drawer_alpha_0001" ? palaceLineage : nullResolver(key)
    }
}
