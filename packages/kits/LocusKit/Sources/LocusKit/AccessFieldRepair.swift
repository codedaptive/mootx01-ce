import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

public enum AccessFieldRepair {
    /// The actor the repair's events record.
    public static let actor = "mootx01-upgrade"
    /// The audit verb of one repaired row.
    public static let verb = "repairAccessField"
    package static let tables: [(name: String, provenance: String)] = [
        ("drawers", "provenance"), ("kg_facts", "provenanceBitmap"), ("tunnels", "provenanceBitmap"),
    ]

    /// The declared bitmap for `bits`, every other bit unchanged:
    /// - a sensitivity field off the four tiers maps up to the next stricter
    ///   tier (1-15 to 16, 17-31 to 32, 33-47 to 48), and a raw above secret
    ///   (49-63) to secret, the strictest tier;
    /// - a trust field above ambient (7-63) maps to ambient (6), the least
    ///   trusted declared raw;
    /// - when that makes the row secret and public together, its exportability
    ///   becomes private (I-22, `FactSourceRegrade.withoutI22`), the stricter
    ///   value;
    /// - a row that is secret and public together, with every value declared,
    ///   is written private too: every peer's seam refuses it, so it would
    ///   never sync again either.
    /// The same rule holds for drawers, facts and tunnels (LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Upgrade). Each mapped field only tightens. A bitmap whose values are all
    /// declared and that is not secret and public is returned unchanged, so a
    /// second run writes nothing.
    public static func declared(_ bits: Int64) -> Int64 {
        guard FactSourceRegrade.unfileableAccess(bits) != nil else { return bits }
        let sensitivity = BitField.extractField(bits, shift: 6, width: 6)
        let tier = FactSourceRegrade.sensitivityTiers.first { $0 >= sensitivity } ?? 48
        var out = BitField.writeField(tier, into: bits, shift: 6, width: 6)
        let trust = BitField.extractField(out, shift: 18, width: 6)
        if !FactSourceRegrade.trustValues.contains(trust) {
            out = BitField.writeField(FactSourceRegrade.trustValues.upperBound, into: out, shift: 18, width: 6)
        }
        return FactSourceRegrade.withoutI22(out)
    }

    /// The reason of one repair event, naming the table and the cause, never
    /// the values: an undeclared value mapped up (with I-22 applied when that
    /// made the row secret and public), or a declared row that was secret and
    /// public written private.
    public static func reason(prior: Int64, table: String) -> String {
        FactSourceRegrade.undeclaredAccess(prior) != nil
            ? "undeclared access value mapped to the next declared value (\(table))"
            : "secret with public exportability written private, I-22 (\(table))"
    }

    package static func fileable(_ adjective: Int64, operational: Int64, provenance: Int64) -> Bool {
        guard let state = FactSourceRegrade.declaredState(adjective) else { return false }
        do {
            try ForbiddenCombinations.check(state: state, fields: BitmapFields(
                adjective: UInt64(bitPattern: adjective), operational: UInt64(bitPattern: operational),
                provenance: UInt64(bitPattern: provenance)))
            return true
        } catch {
            return false
        }
    }
}
