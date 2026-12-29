import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The access fields with no floor on any field: each at its laxest value,
    /// sensitivity normal (raw 0), exportability public (raw 32), trust raw 0
    /// (verbatim, the most trusted). `stricter(fact:source:)` passes a field
    /// at its laxest value through, so a floor field holding it is no floor.
    /// Exportability's laxest raw is 32, not 0: a zero-filled floor would floor
    /// every fact private, so floors are built from this value.
    static let laxestAccess: Int64 = 32 << 12

    /// The fields where `fact` is strictly stricter than `source`, as access
    /// fields (bits 6-23, every other bit clear): each such field holds
    /// `fact`'s value (sensitivity as its canonical tier raw), every other
    /// field its laxest value (`laxestAccess`). Strictness reads as
    /// `stricter` and `tightens` do: decoded sensitivity rank, exportability
    /// leaving public, trust raw rising. This is the per-field floor
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor).
    static func stricterFields(_ fact: Int64, than source: Int64) -> Int64 {
        var out = laxestAccess
        if sensitivityRank(fact) > sensitivityRank(source) {
            out = BitField.writeField(sensitivityTiers[sensitivityRank(fact)], into: out, shift: 6, width: 6)
        }
        if !isPublic(fact) && isPublic(source) { out = BitField.writeField(0, into: out, shift: 12, width: 6) }
        let trust = BitField.extractField(fact, shift: 18, width: 6)
        if trust > BitField.extractField(source, shift: 18, width: 6) {
            out = BitField.writeField(trust, into: out, shift: 18, width: 6)
        }
        return out
    }

    /// The filed-access floor of a fact holding `operational` and `adjective`,
    /// as adjective access fields (bits 6-23, every other bit clear), each
    /// field without a floor at its laxest value:
    /// - the recorded floor (`KGFact.accessFloor`) when bit 17 is set;
    /// - otherwise the fields where the fact is stricter than `source`
    ///   (`stricterFields(_:than:)`), the source's adjective the comparison is
    ///   made against: the source before the write being applied when that is
    ///   known, else the source row now. No write has moved an unrecorded
    ///   fact's access since filing, so these are the fields it was filed
    ///   stricter than its source;
    /// - with no source to compare against (nil), the fact's own access
    ///   fields, every field floored (fail-safe).
    ///
    /// Never secret and public together (`withoutI22`).
    static func floor(operational: Int64, adjective: Int64, source: Int64?) -> Int64 {
        if let recorded = KGFact.accessFloor(operational: operational) { return withoutI22(recorded) }
        guard let source else { return withoutI22(adjective & accessMask) }
        return withoutI22(stricterFields(adjective, than: source))
    }

    /// The floor a peer sent in a row's operational bits 17-35, as access
    /// fields; nil when no operational bitmap was sent or bit 17 is clear. It
    /// is read only through the arrival rule (`normalizedArrival`;
    /// LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Arrived), and refused as the adjective is (`readableAdjective`), naming
    /// the field and never the value: a sensitivity field that is not one of
    /// `sensitivityTiers`, or secret with public (I-22), is a
    /// `constraintViolation`.
    static func readableFloor(_ operational: Int64?) throws -> Int64? {
        guard let operational, let floor = KGFact.accessFloor(operational: operational) else { return nil }
        guard sensitivityTiers.contains(BitField.extractField(floor, shift: 6, width: 6)) else {
            throw StorageError.constraintViolation(
                detail: "operationalBitmap: the floor's sensitivity field (bits 18-23) is not one of the four tiers")
        }
        guard withoutI22(floor) == floor else {
            throw StorageError.constraintViolation(
                detail: "operationalBitmap: the floor holds secret sensitivity with public exportability, I-22")
        }
        return floor
    }

    /// Whether a fact's floor stopped a relaxation: on some access field
    /// `merged` (the merge's result) is laxer than `prior` (the fact before
    /// the write), and `floored` (the merge raised to the floor) keeps that
    /// field stricter than `merged`. The re-grade counts these facts
    /// (`Outcome.heldUp`; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Count).
    static func floorHeld(prior: Int64, merged: Int64, floored: Int64) -> Bool {
        let trust = { (bits: Int64) in BitField.extractField(bits, shift: 18, width: 6) }
        return (sensitivityRank(merged) < sensitivityRank(prior) && sensitivityRank(floored) > sensitivityRank(merged))
            || (isPublic(merged) && !isPublic(prior) && !isPublic(floored))
            || (trust(merged) < trust(prior) && trust(floored) > trust(merged))
    }

    /// `operational` with the floor recorded as `access`'s access fields
    /// (bits 6-23; every other bit of `access` ignored, secret and public
    /// recorded private, `withoutI22`): bit 17 set, bits 18-35 replaced and
    /// bit 36 set (the floor is per field, `KGFact.accessFloorPerFieldMask`).
    /// Every other bit kept.
    static func recordingFloor(_ operational: Int64, access: Int64) -> Int64 {
        (operational & ~KGFact.accessFloorMask) | KGFact.accessFloorRecordedMask | KGFact.accessFloorPerFieldMask
            | ((withoutI22(access) & accessMask) << KGFact.accessFloorShift)
    }

    /// `access` with its trust field at its laxest (raw 0). A sender's floor
    /// is taken without its trust: the arrival rule files the held source's
    /// trust (`arrived`), so a peer's floor never pins a fact less trusted
    /// than that rule files it (a trust above `Trustworthy` hides it from
    /// default recall). LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor (Arrived).
    static func withoutTrust(_ access: Int64) -> Int64 {
        BitField.writeField(0, into: access, shift: 18, width: 6)
    }

    /// `access` with its exportability private (raw 0) when its sensitivity is
    /// secret (raw 48) and its exportability public (raw 32), the combination
    /// I-22 forbids (`ForbiddenCombinations`); unchanged otherwise. A floor is
    /// a lower bound that every later re-grade merges with: one holding I-22
    /// would turn each of those merges into a refusal that rolls back the
    /// source's write, so a floor never holds it.
    static func withoutI22(_ access: Int64) -> Int64 {
        BitField.extractField(access, shift: 6, width: 6) == 48 && isPublic(access)
            ? BitField.writeField(0, into: access, shift: 12, width: 6) : access
    }

    /// The decoded strictness rank of a sensitivity field (bits 6-11): normal
    /// 0, elevated 1, restricted 2, secret 3 (raws 0/16/32/48). A raw outside
    /// the four tiers ranks as secret, the strictest: a merge must never read an
    /// unknown value as laxer than it may be.
    static func sensitivityRank(_ adjective: Int64) -> Int {
        switch BitField.extractField(adjective, shift: 6, width: 6) {
        case 0: return 0
        case 16: return 1
        case 32: return 2
        default: return 3
        }
    }

    /// Whether an exportability field (bits 12-17) is public: raw 32 exactly.
    /// Any other raw reads private, as `AdjectiveExportability` decodes it.
    static func isPublic(_ adjective: Int64) -> Bool {
        BitField.extractField(adjective, shift: 12, width: 6) == 32
    }
}
