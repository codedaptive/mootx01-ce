import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Read the provisioned by-door selector word (`recall_formula_by_door`,
    /// RECALL-PLAN-01 § 8.2) for a recall: the wing override
    /// (`recall_formula_by_door.<wing>`) when the frame names a wing and the
    /// override is set, else the estate value. An absent or malformed value
    /// is nil and the default formula applies. The manifest row store is
    /// RAM-resident, so the reads are dictionary hits.
    internal func provisionedRecallFormulaByDoor(estate: LocusKit.Estate, frame: RecallFrame) async -> Int64? {
        let key = RecallFetchPlan.byDoorMetaKey
        if let wing = Self.wingScope(frame.filterChain),
           let raw = try? await estate.meta(key: "\(key).\(wing)"), let word = RecallFetchPlan.parseByDoorWord(raw) {
            return word
        }
        if let raw = try? await estate.meta(key: key) { return RecallFetchPlan.parseByDoorWord(raw) }
        return nil
    }
}
