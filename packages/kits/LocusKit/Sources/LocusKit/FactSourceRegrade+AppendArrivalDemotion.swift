import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The demotion event of an accepted fact filed contested on arrival
    /// (`normalizedArrival`), appended in the transaction that wrote the row.
    /// It records the bitmap the peer sent as before and the row as filed as
    /// after. The access merge itself writes no event, as for any arrival.
    static func appendArrivalDemotion(_ demotion: ArrivalDemotion, rows: any RowStore, auditLog: any AuditLog,
                                      estateUuid: UUID, actor: String, stamp: () throws -> HLC) async throws {
        guard let row = try await rows.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(demotion.factID)),
            orderBy: [], limit: 1, offset: nil).first else { return }
        let source = try await LocusID.preferredRow(table: "drawers", id: demotion.sourceID, rows: rows)
        let anchor = SubstrateTypes.LatticeAnchor.udcQid(string(source?["udcCode"]), qid: string(source?["wikidataQID"]))
        let operational = int64(row["operationalBitmap"])
        let provenance = int64(row["provenanceBitmap"])
        try await auditLog.append(demotionEvent(estateUuid: estateUuid, factID: demotion.factID, hlc: try stamp(),
            before: (demotion.sent, operational, provenance),
            after: (int64(row["adjectiveBitmap"]), operational, provenance),
            anchor: anchor, actor: actor, reason: demotionReason(sourceID: demotion.sourceID, prior: nil, after: 0)))
    }
}
