import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Operational bits a receiver does not compare: bit 14 (span vectors, a
    /// derived signal each device keeps for itself and that sync clears on
    /// arrival), bit 15 (the review state, which belongs to each device and
    /// which a refresh never writes) and bits 17-36 (the filed-access floor,
    /// which each device records for itself on arrival and on its first
    /// re-grade, `KGFact.accessFloorMask`).
    nonisolated static let receiverLocalOperationalBits: Int64 = KGFact.factVectorsIndexedFlag | (1 << 15)
        | KGFact.accessFloorMask

    /// Whether the rows this device holds agree with a fact result's artifact,
    /// so the result may be accepted. Each artifact fact needs a stored row
    /// with the same claim (source, subject, predicate, object, source digest,
    /// evidence quote). Then:
    /// - a withdrawn machine row (raw 18) agrees: it stays withdrawn and is
    ///   never written;
    /// - a row whose marker and binding name this result must equal the artifact fact on every
    ///   compared column (operational bits 14 and 15 aside,
    ///   `receiverLocalOperationalBits`), carry this result's binding and, for a
    ///   typed fact, its canonical value;
    /// - a row whose marker or binding names another result is the identity
    ///   refresh awaiting this device: it agrees when it is an active-cluster
    ///   machine row with a binding, and acceptance refreshes and rebinds it
    ///   (`DrawerStore.refreshTransferredFacts`).
    nonisolated static func validateReceivedFactRows(_ result: DerivationResult, artifacts: [String: Data],
                                          rowStore: any RowStore) async throws -> Bool {
        guard result.outcome != .completeEmpty else { return true }
        guard artifacts["facts-v1"] != nil || artifacts["canonical-facts-v1"] != nil else { return false }
        let (facts, canonical) = try receivedFacts(artifacts)
        let workDigest = try result.workKey.digest()
        let revisionDigest = try result.workKey.sourceRevision.digest()
        let storedValues = try await FactCanonicalValueStore.values(factIDs: facts.map(\.id), rowStore: rowStore)
        for fact in facts {
            let rows = try await rowStore.query(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)),
                orderBy: [], limit: 1, offset: nil)
            // Stored and received text compare as UTF-8 bytes.
            guard let row = rows.first,
                  ReceivedText.equal(row["sourceDrawerID"], fact.sourceDrawerID),
                  ReceivedText.equal(row["subject"], fact.subject), ReceivedText.equal(row["predicate"], fact.predicate),
                  ReceivedText.equal(row["object"], fact.object), ReceivedText.equal(row["sourceDigest"], fact.sourceDigest),
                  ReceivedText.equal(row["evidenceQuote"], fact.evidenceQuote) else { return false }
            let machine: Bool
            if case .text(let schema)? = row["extractionSchemaVersion"] { machine = !schema.isEmpty } else { machine = false }
            let state = (receiverInteger(row["adjectiveBitmap"]) ?? 0) & 63
            if machine && state == Int64(State.withdrawn.rawValue) { continue }
            let bindings = try await rowStore.query(table: "fact_derivation_bindings",
                where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(fact.id)),
                orderBy: [], limit: 1, offset: nil)
            guard let binding = bindings.first else { return false }
            if row["derivation_result_id"] != .text(result.resultID) || binding["result_id"] != .text(result.resultID) {
                // The marker or the binding names another result: the refresh
                // awaiting this device. The two can arrive from different
                // refresh generations (each table syncs on its own, first
                // arrival wins), and acceptance repairs both.
                // Only within this result's own work key: a typed and an untyped
                // result never take each other's rows.
                guard machine, State(rawValue: Int(state))?.isClusterA == true,
                      case .text(_)? = binding["result_id"],
                      binding["work_key_digest"] == .text(workDigest) else { return false }
                continue
            }
            let local = receiverLocalOperationalBits
            for (column, value) in [("addedBy", fact.addedBy), ("foreignSourceKey", fact.foreignSourceKey),
                                    ("foreignRecordID", fact.foreignRecordID),
                                    ("extractorProviderID", fact.extractorProviderID),
                                    ("extractorModelID", fact.extractorModelID),
                                    ("extractorModelVersion", fact.extractorModelVersion),
                                    ("extractionSchemaVersion", fact.extractionSchemaVersion),
                                    ("searchProjection", fact.searchProjection),
                                    ("searchProjectionVersion", fact.searchProjectionVersion)]
                where !ReceivedText.equal(row[column], value) { return false }
            // `filedAt` travels in reference-date seconds (the fact-result wire
            // form, `FactDerivationAdapter.wireFiledAt`). The stored row's
            // date goes through the same conversion and the two doubles must
            // be equal; a row with no timestamp refuses.
            guard case let .timestamp(filed)? = row["filedAt"],
                  (try? FactDerivationAdapter.wireFiledAt(filed)) == fact.filedAt.timeIntervalSinceReferenceDate
            else { return false }
            guard row["evidenceStart"] == .int(Int64(fact.evidenceStart)),
                  row["evidenceEnd"] == .int(Int64(fact.evidenceEnd)),
                  row["evidenceStartUTF8Byte"] == .int(Int64(fact.evidenceStartUTF8Byte)),
                  row["evidenceEndUTF8Byte"] == .int(Int64(fact.evidenceEndUTF8Byte)),
                  receiverInteger(row["operationalBitmap"]).map({ $0 & ~local }) == fact.operationalBitmap & ~local,
                  try await receivedAdjectiveAgrees(row, fact, rowStore: rowStore),
                  receiverInteger(row["provenanceBitmap"]) == fact.provenanceBitmap,
                  receiverInteger(row["template_bitmap"]) == fact.templateBitmap else { return false }
            guard binding["result_id"] == .text(result.resultID),
                  binding["work_key_digest"] == .text(workDigest),
                  binding["source_revision_digest"] == .text(revisionDigest),
                  case let .int(kind)? = binding["content_kind"],
                  result.workKey.sourceRevision.contextRevision == "content-kind:\(kind)" else { return false }
            if let expected = canonical[fact.id] {
                // The stored row must be the artifact's value as the publisher
                // stores it (`FactDerivationAdapter.storedCanonicalValue`),
                // with the fact's assertion kind, compared whole: the template
                // payload (its confidences included) and the attribution proof
                // with the rest. Only asserted, inferred and hypothesized facts
                // carry a canonical value.
                let assertion: FactAssertionKind
                switch fact.assertionKind {
                case .asserted: assertion = .asserted
                case .inferred: assertion = .inferred
                case .hypothesized: assertion = .hypothesized
                case .contradicted: return false
                }
                guard expected.assertionKind == assertion, let stored = storedValues[fact.id],
                      ReceivedText.equal(value: stored,
                          try FactDerivationAdapter.storedCanonicalValue(expected, assertionKind: fact.assertionKind))
                else { return false }
            }
        }
        return true
    }
}
