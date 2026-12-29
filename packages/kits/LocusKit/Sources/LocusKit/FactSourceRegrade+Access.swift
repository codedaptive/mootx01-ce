import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// Whether an adjective write from `prior` to `after` is a re-grade: any
    /// access field (bits 6-23) differs.
    static func triggers(prior: Int64, after: Int64) -> Bool {
        (prior ^ after) & accessMask != 0
    }

    /// Whether access `after` is stricter than `prior` on at least one field:
    /// - sensitivity: the decoded rank rises (`sensitivityRank`; a raw outside
    ///   the tiers ranks secret);
    /// - exportability: it leaves public (raw 32; any other raw reads private);
    /// - trust: the raw rises. Trust raws order from verbatim (0) to ambient
    ///   (6), most to least trusted; the default recall filter (`Trustworthy`,
    ///   raw below 4) and `trustAtMost` read that order. A raw above 6 is
    ///   unknown and so ranks as the least trusted.
    /// A change can tighten one field and relax another; it still tightens.
    static func tightens(prior: Int64, after: Int64) -> Bool {
        sensitivityRank(after) > sensitivityRank(prior)
            || (isPublic(prior) && !isPublic(after))
            || BitField.extractField(after, shift: 18, width: 6) > BitField.extractField(prior, shift: 18, width: 6)
    }

    /// The adjective bitmap of a fact holding `fact` once its source holds
    /// `source`: the fact's own bits, with the source's access fields.
    static func regraded(fact: Int64, source: Int64) -> Int64 {
        (fact & ~accessMask) | (source & accessMask)
    }

    /// The stricter of `fact`'s and `source`'s access on each field, every
    /// other bit `fact`'s: the access a demoted accepted fact takes
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts).
    /// Sensitivity takes the higher decoded rank (written as its canonical raw),
    /// exportability is public only when both are, and trust takes the higher
    /// raw (less trusted), the order `tightens` and the recall filters read, so
    /// a raw above ambient (6) is kept as it is. It never widens `fact`: a
    /// relaxation the rule withheld from an accepted fact is never delivered by
    /// a later tightening of another field. Public only when both sides are, so
    /// a secret side never yields public (I-22).
    static func stricter(fact: Int64, source: Int64) -> Int64 {
        let rank = max(sensitivityRank(fact), sensitivityRank(source))
        var out = BitField.writeField(sensitivityTiers[rank], into: fact, shift: 6, width: 6)
        out = BitField.writeField(isPublic(fact) && isPublic(source) ? 32 : 0, into: out, shift: 12, width: 6)
        let trust = max(BitField.extractField(fact, shift: 18, width: 6),
                        BitField.extractField(source, shift: 18, width: 6))
        return BitField.writeField(trust, into: out, shift: 18, width: 6)
    }

    /// `adjective` with its state field moved to contested (raw 2), every other
    /// bit kept: the demotion of an accepted fact. It passes the table check
    /// `AuditGate.admit` runs (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope,
    /// Accepted facts): `RowStateAutomaton.validate`
    /// from accepted on `contest`, the cookbook §9.3 edge, over the demoted
    /// bitmaps, and the written state must be the table's next state. Throws
    /// the automaton's error when the table refuses the edge or the demoted
    /// row is a forbidden combination (I-22).
    static func demoted(_ adjective: Int64, operational: Int64, provenance: Int64) throws -> Int64 {
        let contested = (adjective & ~stateField) | Int64(RowState.contested.rawValue)
        let next = try RowStateAutomaton.validate(from: .accepted, on: .contest, targetingFields: BitmapFields(
            adjective: UInt64(bitPattern: contested), operational: UInt64(bitPattern: operational),
            provenance: UInt64(bitPattern: provenance)))
        guard next == .contested else { throw RowStateError.illegalTransition(.accepted, .contest) }
        return contested
    }
}
