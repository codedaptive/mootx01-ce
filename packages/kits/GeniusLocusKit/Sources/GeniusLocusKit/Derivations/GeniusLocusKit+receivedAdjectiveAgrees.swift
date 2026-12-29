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
    internal nonisolated static func receiverInteger(_ value: TypedValue?) -> Int64? {
        switch value { case let .int(n)?, let .bitmap(n)?: n; default: nil }
    }

    /// Whether a stored fact's adjective agrees with the artifact's
    /// (`KGFact.storedAccessAgrees`, against the source this device holds): a
    /// source re-grade, the arrival rule and a drawer landing after its facts
    /// move the stored access fields (bits 6-23), and a tightening contests a
    /// copy the artifact carries accepted (ruling R2 B), while the artifact
    /// keeps what it was published under (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). The
    /// row's recorded filed-access floor (`KGFact.accessFloor`) is passed too: a
    /// re-grade keeps the stricter of the floor and the source, so the stored
    /// trust can be the floor's. A row with no readable adjective never agrees.
    nonisolated static func receivedAdjectiveAgrees(_ row: StorageRow, _ fact: KGFact,
                                                    rowStore: any RowStore) async throws -> Bool {
        guard let stored = receiverInteger(row["adjectiveBitmap"]) else { return false }
        if stored == fact.adjectiveBitmap { return true }
        var source: Int64?
        if !fact.sourceDrawerID.isEmpty, let drawer = try await rowStore.query(table: "drawers",
            where: .idEq(Column(table: "drawers", name: "id"), fact.sourceDrawerID),
            orderBy: [], limit: 1, offset: nil).first {
            source = receiverInteger(drawer["adjectiveBitmap"])
        }
        return KGFact.storedAccessAgrees(stored: stored, artifact: fact.adjectiveBitmap, sourceAdjective: source,
                                         floor: KGFact.accessFloor(operational: receiverInteger(row["operationalBitmap"]) ?? 0))
    }
}
