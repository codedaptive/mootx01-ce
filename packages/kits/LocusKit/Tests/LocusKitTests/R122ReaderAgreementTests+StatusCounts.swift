import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The status counts read an undeclared sensitivity raw as secret, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The status counts read an undeclared sensitivity raw as secret

    // slow: 64 cases, each an Estate.create on a fresh SQLite file (DrawerStore schema, manifest, container fingerprints, root node), one capture, one row write and two countStatusDrawers calls; separate estates isolate each whole-estate delta.
    @Test("sensitivity raw r: countStatusDrawers counts the drawer in active and subjectEligible iff r is 0 or 16",
          arguments: R122ReaderAgreementTests.allRaws)
    func statusCountsReadUndeclaredAsSecret(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        // Take the baseline before the drawer exists, so any row the estate
        // creates on its own cannot skew the expected delta.
        let baseline = try await estate.countStatusDrawers()

        let drawer = try await captureActive(estate, content: "v5 sensitivity raw \(raw)")
        try await setField(drawer, shift: Shift.sensitivity, raw: raw, in: estate)

        let counted = [0, 16].contains(raw)
        let expected = counted ? 1 : 0
        let counts = try await estate.countStatusDrawers()
        #expect(counts.active - baseline.active == expected,
                "sensitivity raw \(raw): active delta \(counts.active - baseline.active), expected \(expected)")
        #expect(counts.subjectEligible - baseline.subjectEligible == expected,
                "sensitivity raw \(raw): subjectEligible delta \(counts.subjectEligible - baseline.subjectEligible), expected \(expected)")

        // The decoder agrees with the count: the drawer is bulk-exportable exactly when it counts.
        let stored = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(stored.adjectiveSensitivity.isBulkExportable == counted,
                "sensitivity raw \(raw): Drawer.adjectiveSensitivity.isBulkExportable")
    }
}
