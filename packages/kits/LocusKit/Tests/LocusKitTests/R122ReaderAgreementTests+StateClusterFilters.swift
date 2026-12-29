import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The state cluster filters admit only declared raws, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The state cluster filters admit only declared raws of their cluster

    /// The declared state raws of each cluster. Raw 33 is tombstoned and every
    /// filter excludes it, so it appears in none of these sets. Undeclared raws
    /// (4-15, 20-31, 34-63) appear in none of them either.
    private enum Cluster {
        static let knowNow: Set<Int64> = [0, 1, 2, 3]
        static let knewPast: Set<Int64> = [16, 17, 18, 19]
        static let terminal: Set<Int64> = [32]
    }

    /// Each cluster predicate under both of its spellings, with the raws it admits.
    /// A function rather than a stored static, so the non-stored tuple needs no
    /// Sendable conformance.
    private static func clusterFilters() -> [(name: String, filter: Filter, admits: Set<Int64>)] {
        [
            ("currentlyBelieve", .currentlyBelieve, Cluster.knowNow),
            ("stateInCluster(.knowNow)", .stateInCluster(.knowNow), Cluster.knowNow),
            ("usedToBelieve", .usedToBelieve, Cluster.knewPast),
            ("stateInCluster(.knewPast)", .stateInCluster(.knewPast), Cluster.knewPast),
            ("knewOnceAndErased", .knewOnceAndErased, Cluster.terminal),
            ("stateInCluster(.terminal)", .stateInCluster(.terminal), Cluster.terminal),
        ]
    }

    // slow: 64 cases, each an Estate.create on a fresh SQLite file (DrawerStore schema, manifest, container fingerprints, root node), one capture, one row write and six drained recalls.
    @Test("state raw r: each cluster filter admits the row iff r is a declared raw of that cluster; an undeclared raw matches none",
          arguments: R122ReaderAgreementTests.allRaws)
    func clusterFiltersAdmitOnlyDeclaredRaws(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(estate, content: "v1 state raw \(raw)")
        try await setField(drawer, shift: Shift.state, raw: raw, in: estate)

        var mismatches: [String] = []
        for (name, filter, admits) in Self.clusterFilters() {
            // The frame's own chain holds the cluster filter, so no state default is inserted.
            let rows = await drain(estate.recall(RecallFrame(filterChain: [filter]), now: TestInstant.now))
            let admitted = rows.contains { $0.id == drawer.id }
            if admitted != admits.contains(raw) {
                mismatches.append("\(name) admitted=\(admitted), expected \(admits.contains(raw))")
            }
        }
        #expect(mismatches.isEmpty, "state raw \(raw): \(mismatches.joined(separator: "; "))")
    }
}
