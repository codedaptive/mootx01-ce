import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// LOCUSKIT_SPEC § B-8c: the readers agree on undeclared adjective raws.
//
// A raw that a field does not declare reads as the safest tier of its axis, and
// every reader must agree on that. These tests drive the shipped entry points
// over every raw 0...63 of the axis under test:
//   - state cluster filters, through `Estate.recall`: a cluster filter admits a
//     row only when its state raw is a declared raw of that cluster
//     (LOCUSKIT_SPEC § 5, The recall filters and the typed accessors).
//   - sensitivity ceiling, through `Estate.recall`: an undeclared sensitivity raw
//     reads as secret (48), so it clears no ceiling below secret (LOCUSKIT_SPEC
//     § 5, The per-axis read-up rule).
//   - fact ceiling, through `Estate.queryFacts`: the same read-up on a KG fact.
//   - status counts, through `Estate.countStatusDrawers`: a drawer counts only at
//     a declared normal or elevated sensitivity (LOCUSKIT_SPEC § STATUS_COUNTS).
// The inbound ceiling runs from SensitivityCeilingConformanceTests; the accept
// floor from AdjectiveFailClosedDecodeTests.
//
// Liveness (LOCUSKIT_SPEC § 5, Liveness). A state raw is live only when it is a
// declared raw of cluster A (0-3). An undeclared state raw reads as `.rejected`
// through the typed accessor, so every reader that asks "is this live?" treats it
// as retired, the same as raw 32. The readers covered:
//   - kg-fact listings and counts: allKGFacts, kgFacts(forDrawerID:),
//     kgFacts(subjectEq:), countStatusKGFacts.
//   - fact query, through `Estate.queryFacts`: the fact's own state, and the state
//     of its source drawer (a source counts when it is an extraction source).
//   - extraction source: Drawer.isFactExtractionSource and its SQL predicate, both
//     true exactly for cluster A plus superseded (16), and the debt the estate
//     reads through that predicate (`Estate.factExtractionDebtBatch`,
//     `Estate.countFactExtractionDebt`).
//   - encoder activation: clears bit 14 on live facts only.
//   - inbound sync: InboundDeviceLocalBits sets bit 14 on a row read as retired,
//     called directly and through the sync seam the engine writes through
//     (`SensitivityFilteredStorage` insertSync and upsertSync).
//   - fact vector debt and holders: debt admits live facts with bit 14 clear, the
//     holder page and count admit retired facts with bit 14 set, paged across both reads.
//   - derivation binding: filterAcceptedFactDerivations reads the source as an
//     extraction source (Drawer.isFactExtractionSource), so a bound fact on an
//     undeclared-raw source is not visible.
//   - livingSuccessorInLineage: a successor is living only in cluster A.
//   - publication and identity: a stored fact at an undeclared raw is inactive for
//     publication, and identity inheritance lends a stored id only to cluster A
//     and to withdrawn (18), through `DrawerStore.inheritStoredFactIdentities`
//     and through its matching rule `assignStoredFactIdentities`.
//
// Declared raws (cookbook §2.3, see Adjectives.swift; verified in both ports):
//   state       0-3 (cluster A), 16-19 (cluster B), 32-33 (cluster C; 33 tombstoned)
//   sensitivity 0 normal, 16 elevated, 32 restricted, 48 secret
// The state cluster of a raw is `(raw >> 4) & 3`, so an undeclared state raw can
// fall inside a cluster it does not belong to; the cluster filters must refuse it.
//
// Every case builds a row that is otherwise valid: state active (raw 0), trust
// verbatim (raw 0), sensitivity normal (raw 0) unless the case sets it, and
// non-empty content. A case changes only the bits of the axis under test.

@Suite("R-122 reader agreement on undeclared adjective raws", .scratchDirectory)
struct R122ReaderAgreementTests {

    /// Bit offsets of the adjective axes in `adjectiveBitmap` (cookbook §2.3).
    enum Shift {
        static let state = 0
        static let sensitivity = 6
    }

    /// Every raw of a 6-bit adjective field.
    static let allRaws: [Int64] = (0...63).map { Int64($0) }

    let filedAt = Date(timeIntervalSince1970: 1_790_000_000)

    /// A fresh estate on a fresh database, owned by one test owner.
    func makeEstate() async throws -> Estate {
        try await Estate.create(storage: TestStorage.sqlite(TestStorage.tempURL()),
                                owner: OwnerCredentials(ownerIdentifier: "r122-owner"), now: filedAt)
    }

    /// One active drawer with non-empty content and the default axes.
    func captureActive(_ estate: Estate, content: String) async throws -> Drawer {
        try await estate.capture(CaptureFrame(
            content: content,
            channel: .typed,
            room: "r122-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "r122-agent",
            embeddingModelID: "minilm-v6"
        ), now: filedAt)
    }

    /// Writes `raw` into the six bits at `shift` and keeps every other bit of the
    /// row's bitmap. The write goes straight to the row store because the verbs
    /// do not store an undeclared raw: the point is to put it on disk.
    func setField(_ drawer: Drawer, shift: Int, raw: Int64, in estate: Estate) async throws {
        let current = try #require(try await estate._peekDrawer(id: drawer.id)).adjectiveBitmap
        let next = (current & ~(Int64(63) << shift)) | (raw << shift)
        _ = try await estate.store.storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(next)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    /// Every row of a recall stream, across all of its pages.
    func drain(_ stream: RecallStream) async -> [Drawer] {
        var collected: [Drawer] = []
        for await page in stream { collected.append(contentsOf: page.rows) }
        return collected
    }
}
