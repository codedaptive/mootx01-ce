import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// Whether a fact holding `adjective` is in the re-grade's scope for every
    /// source write: active, pending or contested.
    static func covers(_ adjective: Int64) -> Bool {
        adjective & stateField < Int64(RowState.accepted.rawValue)
    }

    /// Whether a fact holding `adjective` is accepted (raw 3): in scope only
    /// when its source's write tightens.
    static func isAccepted(_ adjective: Int64) -> Bool {
        adjective & stateField == Int64(RowState.accepted.rawValue)
    }

    static func declaredState(_ adjective: Int64) -> RowState? {
        RowState(rawValue: UInt8(adjective & stateField))
    }

    /// The source's stored facts the re-grade can write: active, pending and
    /// contested, and accepted too when `includingAccepted` (the source's write
    /// tightens). Read through `sourceDrawerID` (indexed,
    /// `idx_kg_facts_sourceDrawer`) and filtered here, so no generated column
    /// is needed.
    static func coveredFacts(sourceID: String, rows: any RowStore,
                             includingAccepted: Bool) async throws -> [StorageRow] {
        try await rows.query(table: "kg_facts",
            where: .idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceID),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: nil, offset: nil)
            .filter {
                guard let storedSource = LocusID.storageText($0["sourceDrawerID"]) else { return false }
                let adjective = int64($0["adjectiveBitmap"])
                return LocusID.key(storedSource).utf8.elementsEqual(LocusID.key(sourceID).utf8)
                    && (covers(adjective) || (includingAccepted && isAccepted(adjective)))
            }
    }

    /// The audit events a re-grade of `facts` appends: one per fact, plus one
    /// more per accepted fact for its demotion. `DrawerStore` reserves this
    /// many stamps.
    static func eventCount(_ facts: [StorageRow]) -> Int {
        facts.count + facts.filter { isAccepted(int64($0["adjectiveBitmap"])) }.count
    }
}
