import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The sensitivity ceiling reads an undeclared raw as secret, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The sensitivity ceiling reads an undeclared raw as secret

    /// The sensitivity tier a stored raw reads as: a declared raw reads as itself,
    /// and an undeclared raw reads as `.secret` (48), the most restricted tier.
    /// The ceiling must use this value, not the raw.
    private static func effectiveSensitivity(_ raw: Int64) -> Int64 {
        [0, 16, 32, 48].contains(raw) ? raw : 48
    }

    // slow: 64 cases, each an Estate.create on a fresh SQLite file (DrawerStore schema, manifest, container fingerprints, root node), one capture, one row write and five drained recalls.
    @Test("sensitivity raw r: default recall and every sensitivityAtMost ceiling admit the row iff its effective raw is at or below the ceiling",
          arguments: R122ReaderAgreementTests.allRaws)
    func sensitivityCeilingReadsUndeclaredAsSecret(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(estate, content: "v2 sensitivity raw \(raw)")
        try await setField(drawer, shift: Shift.sensitivity, raw: raw, in: estate)
        let effective = Self.effectiveSensitivity(raw)
        var mismatches: [String] = []

        // An empty chain takes every default. The default sensitivity ceiling is
        // `.elevated`, so a row is returned only when its effective raw is 0 or 16.
        let defaultRows = await drain(estate.recall(RecallFrame(filterChain: []), now: TestInstant.now))
        let defaultAdmitted = defaultRows.contains { $0.id == drawer.id }
        let defaultExpected = effective <= Int64(AdjectiveSensitivity.elevated.rawValue)
        if defaultAdmitted != defaultExpected {
            mismatches.append("default recall admitted=\(defaultAdmitted), expected \(defaultExpected)")
        }

        // An explicit ceiling suppresses the default, so each one is its own check.
        for ceiling in [AdjectiveSensitivity.normal, .elevated, .restricted, .secret] {
            let rows = await drain(estate.recall(RecallFrame(filterChain: [.sensitivityAtMost(ceiling)]), now: TestInstant.now))
            let admitted = rows.contains { $0.id == drawer.id }
            let expected = effective <= Int64(ceiling.rawValue)
            if admitted != expected {
                mismatches.append("sensitivityAtMost(.\(ceiling)) admitted=\(admitted), expected \(expected)")
            }
        }
        #expect(mismatches.isEmpty,
                "sensitivity raw \(raw) (effective \(effective)): \(mismatches.joined(separator: "; "))")
    }
}
