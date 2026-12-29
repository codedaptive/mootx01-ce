import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The reason a demotion event records. With the source's prior access
    /// known it names the change; without it (a drawer that lands after its
    /// facts, a held row whose stored bitmap cannot be read, an arrival, the
    /// upgrade backfill) it names the source holding stricter access. Access
    /// fields print as lowercase hex of bits 6-23 in place.
    static func demotionReason(sourceID: String, prior: Int64?, after: Int64) -> String {
        guard let prior else { return "contested: source \(sourceID) holds stricter access than this accepted fact" }
        return "contested: source \(sourceID) tightened its access from \(String(prior & accessMask, radix: 16))"
            + " to \(String(after & accessMask, radix: 16))"
    }

    /// Re-derives the access fields of the source's facts from the source row
    /// as `rows` holds it now, appending each event to `auditLog`. Run inside
    /// the transaction that wrote the source, so the source write and the
    /// cascade commit together. `stamp` supplies one HLC per event.
    ///
    /// `priorSource` is the source's adjective bitmap before the write. When
    /// the write tightens its access (`tightens`), or `priorSource` is nil
    /// (the prior is unknown: a drawer that lands after its facts, or a held
    /// row whose stored bitmap cannot be read), the source's accepted facts are
    /// in scope: each one whose source is stricter on some field is demoted
    /// (`demotionVerb` event) and then takes the stricter of its own access and
    /// the source's on each field (`stricter(fact:source:)`), never a wholesale
    /// copy. An accepted fact its source is nowhere stricter than is left as it
    /// is.
    ///
    /// `merge` is the rule that files each fact, and each field is then raised
    /// to the fact's filed-access floor (`floor(operational:adjective:source:)`,
    /// an unrecorded one read against `priorSource`, or the source now when
    /// that is nil). `landing` is set when the drawer lands after facts filed
    /// elsewhere: an unrecorded floor is then read from the fact as the
    /// arrival rule would file it (`arrived(sent:held:)`, which takes the
    /// held trust), so a fact sent no floor records the same floor, trust
    /// included, whether it arrived before its drawer or after it (with a
    /// recorded sender floor and a receiver holding an older drawer, the
    /// drawer-first order also joins the fields stricter than that drawer):
    /// `regraded(fact:source:)`, which takes the source's access fields, for a
    /// re-grade of a drawer this device holds (the local re-grade, and a peer's
    /// re-grade of a held drawer, as the origin applied it);
    /// `arrived(sent:held:)` when a drawer lands after facts filed elsewhere
    /// (the tighten-only merge); `stricter(fact:source:)` for the upgrade repair
    /// (`LaxFactRegrade`).
    @discardableResult
    static func apply(sourceID: String, priorSource: Int64?, rows: any RowStore, auditLog: any AuditLog,
                      estateUuid: UUID, actor: String,
                      merge: (Int64, Int64) -> Int64 = { regraded(fact: $0, source: $1) },
                      landing: Bool = false,
                      stamp: () throws -> HLC) async throws -> Outcome {
        guard let source = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: rows) else { return Outcome() }
        let sourceAdjective = int64(source["adjectiveBitmap"])
        let includingAccepted = priorSource.map { tightens(prior: $0, after: sourceAdjective) } ?? true
        var outcome = Outcome()
        for row in try await coveredFacts(sourceID: sourceID, rows: rows, includingAccepted: includingAccepted) {
            let result = try await write(fact: row, source: source, sourceID: sourceID, priorSource: priorSource,
                                         landing: landing, merge: merge,
                                         reason: demotionReason(sourceID: sourceID, prior: priorSource, after: sourceAdjective),
                                         rows: rows, auditLog: auditLog, estateUuid: estateUuid, actor: actor, stamp: stamp)
            if result.heldUp { outcome.heldUp += 1 }
            switch result.write {
            case .unchanged: break
            case .regraded: outcome.regraded += 1
            case .demoted: outcome.regraded += 1; outcome.demoted += 1
            }
        }
        return outcome
    }

    /// The reason of a re-grade event that records a fact's floor and leaves
    /// its access as it is: the first floor of a fact filed stricter than its
    /// source, or the upgrade repair's re-derived floor (`LaxFactRegrade`).
    static func floorRecordedReason(_ sourceID: String) -> String {
        "filed-access floor recorded from source \(sourceID)"
    }
}
