import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    func follow(_ plan: RegradePlan?, _ demotion: FactSourceRegrade.ArrivalDemotion?,
                rows: any RowStore, auditLog: any AuditLog, at instant: Date) async throws {
        if let plan { try await regrade(plan, rows: rows, auditLog: auditLog, at: instant) }
        if let demotion {
            let estate = try await FactSourceRegrade.estateIdentity(rows: rows)
            try await FactSourceRegrade.appendArrivalDemotion(demotion, rows: rows, auditLog: auditLog,
                estateUuid: estate.uuid, actor: FactSourceRegrade.inboundActor,
                stamp: { try EstateClock.estateStamp(estateText: estate.raw, now: instant) })
            inboundSyncLog.info("inbound fact filed contested: its held source holds stricter access")
        }
    }

    // MARK: Inbound source re-grade

    /// The source re-grade an inbound drawer row carries, decided before the
    /// write: the drawer's id when the row is a drawer that sends an
    /// `adjectiveBitmap` and either changes any access field of a held drawer
    /// (bits 6-23, `FactSourceRegrade.triggers`; a held row whose stored bitmap
    /// cannot be read counts as changed), or is a drawer this
    /// device does not hold yet whose facts arrived first. Nil for any other
    /// row, so a new drawer with no facts here costs no transaction. On drawers
    /// and kg_facts a governed column sent under another letter case is refused
    /// first (`FactSourceRegrade.refuseCaseVariantColumns`), and an
    /// `adjectiveBitmap` that is not an int or bitmap, whose sensitivity field
    /// is not one of the four tiers, whose trust field is not a declared trust
    /// raw, or that is secret and public together (I-22), is refused before any
    /// write (`FactSourceRegrade.readableAdjective`). A tunnels row is refused
    /// for an `adjectiveBitmap` sent under another letter case and by the same
    /// four refusals, I-22 included (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    /// Receiver, Tunnels), and carries no re-grade.
    ///
    /// The reads here, in `InboundDeviceLocalBits.apply` and in
    /// `FactSourceRegrade.normalizedArrival` run on `base` before the write's
    /// transaction. That is sound because every engine applies inbound records
    /// one at a time on one task; nothing else writes these rows from a peer in
    /// between, and the re-grade itself re-reads inside the transaction. A local
    /// re-grade of the source that commits between the arrival read and the
    /// fact's insert is not covered: the fact keeps the access it was filed
    /// with until the source's next re-grade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
    func regradePlan(table: String, _ values: [String: TypedValue]) async throws -> RegradePlan? {
        guard table == "drawers" || table == "kg_facts" || table == "tunnels" else { return nil }
        try FactSourceRegrade.refuseCaseVariantColumns(table: table, values)
        if table == "tunnels" {
            _ = try FactSourceRegrade.readableAdjective(values)
            return nil
        }
        guard let after = try FactSourceRegrade.readableAdjective(values), table == "drawers",
              case .text(let sourceID)? = values["id"] else { return nil }
        let row = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: base)
        guard let row else {
            // The arrival merge only tightens, so accepted facts that arrived
            // first count too.
            return try await FactSourceRegrade.coveredFacts(sourceID: sourceID, rows: base,
                                                            includingAccepted: true).isEmpty
                ? nil : RegradePlan(sourceID: sourceID, held: false, prior: nil)
        }
        guard let prior = Self.storedAdjective(row) else {
            return RegradePlan(sourceID: sourceID, held: true, prior: nil)
        }
        return FactSourceRegrade.triggers(prior: prior, after: after)
            ? RegradePlan(sourceID: sourceID, held: true, prior: prior) : nil
    }

    static func storedAdjective(_ row: StorageRow) -> Int64? {
        switch row["adjectiveBitmap"] {
        case .bitmap(let bits)?, .int(let bits)?: return bits
        default: return nil
        }
    }

    private func regrade(_ plan: RegradePlan, rows: any RowStore, auditLog: any AuditLog,
                         at instant: Date) async throws {
        let estate = try await FactSourceRegrade.estateIdentity(rows: rows)
        let outcome = try await FactSourceRegrade.apply(sourceID: plan.sourceID, priorSource: plan.prior,
            rows: rows, auditLog: auditLog, estateUuid: estate.uuid, actor: FactSourceRegrade.inboundActor,
            merge: plan.held ? { FactSourceRegrade.regraded(fact: $0, source: $1) }
                             : { FactSourceRegrade.arrived(sent: $0, held: $1) },
            landing: !plan.held,
            stamp: { try EstateClock.estateStamp(estateText: estate.raw, now: instant) })
        if let summary = outcome.summary {
            inboundSyncLog.info("inbound source re-grade: \(summary, privacy: .public)")
        }
    }
}
