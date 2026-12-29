import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// A successor is living only in cluster A, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - A successor is living only in cluster A

    @Test("state raw r: livingSuccessorInLineage names a successor at raw r iff r is 0-3",
          arguments: R122ReaderAgreementTests.liveRaws)
    func successorIsLivingOnlyInClusterA(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        let first = try await captureActive(estate, content: "l7 first raw \(raw)")
        let second = try await captureActive(estate, content: "l7 second raw \(raw)")
        let lineage = UUID()
        for drawer in [first, second] {
            _ = try await estate.store.storage.rowStore.update(
                table: "drawers", values: ["lineageID": .text(lineage.uuidString)],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
        }
        try await setField(second, shift: Shift.state, raw: raw, in: estate)

        let successor = try await estate.store.livingSuccessorInLineage(lineageID: lineage, excludingID: first.id)
        let expected: String? = Self.isCurrentlyBelieved(raw) ? second.id : nil
        #expect(successor == expected,
                "state raw \(raw): livingSuccessorInLineage=\(successor ?? "nil"), expected \(expected ?? "nil")")
    }
}
