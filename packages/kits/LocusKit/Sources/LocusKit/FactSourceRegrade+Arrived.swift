import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The adjective bitmap a fact is filed with when it carries `sent` and its
    /// source holds `held` on this device, and the two came from different
    /// places: an arriving fact under a held source (the arrival rule), or
    /// facts that arrived before their drawer when the drawer lands. Each
    /// access field takes the stricter side, compared by decoded rank, never
    /// raw integer:
    /// - sensitivity: the higher `sensitivityRank`, written as its canonical raw;
    /// - exportability: public only when both sides are public, else private (0);
    /// - trust: the held source's, this device's current grade of the source.
    ///   Trust does not gate export or sync, but default recall filters on it
    ///   (`Trustworthy`).
    /// Every other bit is `sent`'s. The rule only tightens what the peer filed:
    /// copying the held side wholesale could make a fact more exportable or less
    /// sensitive here than where it was filed. Stricter sensitivity and
    /// exportability never yield secret and public together from two sides
    /// that are each not: the seam refuses a sent value that is
    /// (`readableAdjective`), and a gate-admitted drawer never is.
    static func arrived(sent: Int64, held: Int64) -> Int64 {
        let rank = max(sensitivityRank(sent), sensitivityRank(held))
        var filed = BitField.writeField(sensitivityTiers[rank], into: sent, shift: 6, width: 6)
        filed = BitField.writeField(isPublic(sent) && isPublic(held) ? 32 : 0, into: filed, shift: 12, width: 6)
        return BitField.writeField(BitField.extractField(held, shift: 18, width: 6), into: filed, shift: 18, width: 6)
    }
}
