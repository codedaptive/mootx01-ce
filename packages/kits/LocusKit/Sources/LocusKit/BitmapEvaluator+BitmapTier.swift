import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Bitmap-tier evaluation (§ 7.9.2 / § 7.9.3)

    /// Tombstone exclusion is enforced here, independent of the chain:
    /// a row with `state == 33` (`State.tombstoned`) never surfaces, even
    /// if the caller's chain would otherwise admit it. Per spec § 7.9.4.
    static func evaluateBitmapTier(
        chain: [Filter], adj: Int64, op: Int64, prov: Int64
    ) -> Bool {
        let stateVal = shiftExtract(adj, shift: adjStateShift, mask: adjStateMask)
        guard stateVal != stateTombstone else { return false }
        return chain.allSatisfy { evaluateOne($0, adj: adj, op: op, prov: prov) }
    }

    /// True when the state raw in `adj` is one of the declared raws in `raws`, a
    /// `DeclaredStateRaws` set. The check is on the raw itself: a cluster admits
    /// its declared raws and no undeclared raw, even one whose cluster bits match.
    static func stateRawIn(_ adj: Int64, _ raws: [Int64]) -> Bool {
        DeclaredStateRaws.contains(shiftExtract(adj, shift: adjStateShift, mask: adjStateMask), raws)
    }

    /// `.sensitivityAtMost(ceiling)` as the recall filter reads it: a declared
    /// sensitivity raw compares as itself, and an undeclared raw compares as
    /// `.secret` (raw 48), the reading `Drawer.adjectiveSensitivity` gives. An
    /// undeclared row is therefore admitted only by a `.secret` ceiling.
    static func sensitivityAtMost(_ adj: Int64, ceiling: AdjectiveSensitivity) -> Bool {
        // Six-bit sensitivity field, unshifted.
        let raw = Int(shiftExtract(adj, shift: adjSensShift, mask: 0x3F))
        let effective = AdjectiveSensitivity(rawValue: raw) ?? .secret
        return effective.rawValue <= ceiling.rawValue
    }
}
