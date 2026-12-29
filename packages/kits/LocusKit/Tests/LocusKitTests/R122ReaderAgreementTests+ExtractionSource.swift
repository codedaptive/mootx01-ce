import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The extraction source is cluster A plus superseded, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The extraction source is cluster A plus superseded

    @Test("state raw r: Drawer.isFactExtractionSource is true iff r is 0-3 or 16 and the drawer is not tombstoned",
          arguments: R122ReaderAgreementTests.allRaws)
    func extractionSourceProperty(_ raw: Int64) {
        let expected = Self.isCurrentlyBelieved(raw) || raw == 16
        let live = Drawer(id: "r122-l3-\(raw)", content: "l3 raw \(raw)", parentNodeId: "r122-room",
                          addedBy: "r122-agent", filedAt: filedAt, embeddingModelID: "minilm-v6",
                          adjectiveBitmap: raw)
        #expect(live.isFactExtractionSource == expected,
                "state raw \(raw): isFactExtractionSource=\(live.isFactExtractionSource), expected \(expected)")
        let tombstoned = Drawer(id: "r122-l3t-\(raw)", content: "l3 raw \(raw)", parentNodeId: "r122-room",
                                addedBy: "r122-agent", filedAt: filedAt, embeddingModelID: "minilm-v6",
                                tombstonedAt: filedAt, adjectiveBitmap: raw)
        #expect(!tombstoned.isFactExtractionSource, "state raw \(raw): a tombstoned drawer is never a source")
    }

    @Test("state raw r: the SQL extraction-source predicate matches the stored drawer iff r is 0-3 or 16, and agrees with the property",
          arguments: R122ReaderAgreementTests.liveRaws)
    func extractionSourcePredicateAgreesWithProperty(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(estate, content: "l3 sql raw \(raw)")
        try await setField(drawer, shift: Shift.state, raw: raw, in: estate)
        let expected = Self.isCurrentlyBelieved(raw) || raw == 16

        let matched = try await estate.store.storage.rowStore.count(table: "drawers", where: .and([
            .eq(Column(table: "drawers", name: "id"), .text(drawer.id)),
            DrawerStore.factExtractionSourcePredicate,
        ]))
        #expect(matched == (expected ? 1 : 0), "state raw \(raw): SQL predicate matched=\(matched), expected \(expected)")
        let stored = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(stored.isFactExtractionSource == expected,
                "state raw \(raw): stored isFactExtractionSource disagrees with the SQL predicate")
    }

    @Test("state raw r: the estate's fact-extraction debt batch and count admit a captured drawer iff r is 0-3 or 16",
          arguments: R122ReaderAgreementTests.liveRaws)
    func extractionDebtFollowsTheSourceReading(_ raw: Int64) async throws {
        let estate = try await makeEstate()
        let drawer = try await captureActive(estate, content: "l3 debt raw \(raw)")
        // A fresh capture is owed extraction: active, non-empty content, the
        // facts-extracted bit clear. The count here is the baseline the raw
        // write moves, so rows the estate files on its own do not matter.
        #expect(try await estate.factExtractionDebtBatch(limit: 100).map(\.id).contains(drawer.id),
                "state raw \(raw): the fresh capture is owed extraction")
        let owedBefore = try await estate.countFactExtractionDebt()
        try await setField(drawer, shift: Shift.state, raw: raw, in: estate)
        let expected = Self.isCurrentlyBelieved(raw) || raw == 16

        let batch = try await estate.factExtractionDebtBatch(limit: 100).map(\.id)
        #expect(batch.contains(drawer.id) == expected,
                "state raw \(raw): debt batch admitted=\(batch.contains(drawer.id)), expected \(expected)")
        #expect(try await estate.countFactExtractionDebt() == owedBefore - (expected ? 0 : 1),
                "state raw \(raw): countFactExtractionDebt")
    }
}
