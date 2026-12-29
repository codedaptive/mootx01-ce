import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The liveness fixtures the liveness tests share, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Liveness: an undeclared state raw reads as retired

    /// The state raws the liveness families seed. 0-3 are the live cluster; 4 and
    /// 15 are undeclared inside it; 16 and 18 are cluster B; 20, 31, 48 and 63 are
    /// undeclared outside every cluster; 32 is the terminal raw; 33 is the tombstone.
    static let liveRaws: [Int64] = [0, 1, 2, 3, 4, 15, 16, 18, 20, 31, 32, 33, 48, 63]

    /// Whether a state raw is a declared raw of cluster A. A literal in the test,
    /// so the expectation does not read the production definition it checks.
    static func isCurrentlyBelieved(_ raw: Int64) -> Bool {
        [0, 1, 2, 3].contains(raw)
    }

    /// SHA-256 of `text` as lowercase hex: the digest the fact enumeration checks
    /// a fact's `sourceDigest` against.
    private static func sha256Hex(_ text: String) -> String {
        SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
    }

    /// Files a KG fact with the declared raw 0 and then writes `raw` into its row.
    /// The write goes to the row directly, as the drawer cases do, so the readers
    /// see the undeclared raw. `indexed` sets bit 14 (span vectors indexed) after
    /// filing: `addKGFact` strips bit 14 from the inserted values (bit 14 is never
    /// set on insert), so the bit is set through `setFactVectorsIndexed`, as the
    /// fact-vector tests do.
    func fileFact(_ store: DrawerStore, storage: any Storage, id: String, raw: Int64,
                  sourceDrawerID: String = "", indexed: Bool = false) async throws {
        let fact = KGFact(id: id, subject: "s-\(id)", predicate: "p", object: "o",
                          sourceDrawerID: sourceDrawerID, filedAt: filedAt)
        try await store.addKGFact(fact)
        _ = try await storage.rowStore.update(
            table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(raw)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        if indexed {
            _ = try await store.setFactVectorsIndexed(factID: id, indexed: true)
        }
    }

    /// Files a fact that `Estate.queryFacts` can return: the source digest the
    /// enumeration checks, and a canonical value under the development catalog.
    /// The fact's own state raw is written afterwards, as `fileFact` does.
    func fileEnumerableFact(_ estate: Estate, storage: any Storage, id: String,
                            sourceID: String, sourceText: String, factRaw: Int64) async throws {
        let fact = KGFact(
            id: id, subject: "ann-\(id)", predicate: "works_at", object: "acme",
            sourceDrawerID: sourceID, addedBy: "r122-fixture",
            evidenceQuote: sourceText, evidenceStart: 0, evidenceEnd: sourceText.unicodeScalars.count,
            evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: sourceText.utf8.count,
            sourceDigest: Self.sha256Hex(sourceText),
            extractorProviderID: "fixture", extractorModelID: "fixture", extractorModelVersion: "1",
            extractionSchemaVersion: "r122-v1",
            adjectiveBitmap: 0, filedAt: filedAt)
        try await estate.store.addKGFact(fact)
        _ = try await storage.rowStore.update(
            table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(factRaw)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
            catalogID: "fact-shapes-development-v1",
            catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
            shapeID: "work", predicateID: "works_at", valueType: .text, normalizedValue: "acme",
            temporalPrecision: nil, assertionKind: .asserted, polarity: .positive, modality: .factual,
            attribution: nil, payloadVersion: 1, templatePayload: nil),
            factID: id, rowStore: storage.rowStore)
    }

    /// A registry row for the encoder-activation family.
    func encoderRow(_ modelID: String) -> EncoderModelRow {
        EncoderModelRow(modelID: modelID, modelVersion: "r1", dim: 384,
                        queryPrefix: "", docPrefix: "", pooling: .mean,
                        tokenizerHash: "sha256-of-vocab", windowWords: 60,
                        overlapDivisor: 2, maxSpans: 32, maxSequence: 256)
    }
}
