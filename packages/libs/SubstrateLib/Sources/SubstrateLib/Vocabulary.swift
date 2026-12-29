// Vocabulary.swift
//
// The admitted vocabulary and the validator that freezes it. Both live
// here because `Vocabulary`'s only initializer is fileprivate, so only
// `VocabularyValidator.freeze` can construct one.

/// The admitted vocabulary for an instance: the substrate basis plus
/// the frozen per-instance union of wired consumers. Constructed only
/// through `VocabularyValidator.freeze`, which guarantees the union is
/// non-overlapping, basis-disjoint, and width-sane.
public struct Vocabulary: Sendable {

    /// Substrate-owned slots, universal across every instance and every
    /// federation peer — the slots the fold and the access path
    /// interpret, so they must be identical everywhere (the federation
    /// minimum). Adjective layout per cookbook §2.3: state 0-5,
    /// sensitivity 6-11, exportability 12-17, trust 18-23, flags 24-26.
    /// Basis fields derive their legal value sets from the SubstrateLib
    /// adjective enums (AuditState, AuditSensitivity, AuditExportability,
    /// AuditTrust) via `allCases.map { $0.rawValue }`.
    public static let basis: Set<FieldSlot> = [
        // Enumerated value sets per cookbook §2.3: a basis field admits
        // only its declared raws, so the gate refuses a non-scale-gapped
        // sensitivity/trust the way it refuses an undeclared field. State
        // additionally gets the verb-consistency check in `admit`.
        //
        // legalValues are derived from the SubstrateLib-local adjective
        // enums (AuditState, AuditSensitivity, AuditExportability,
        // AuditTrust). Adding a case to one of those enums automatically
        // extends the gate vocabulary without a manual integer update.
        // Cross-layer parity vs LocusKit's types is enforced by
        // GuardianPairParityTests in LocusKitTests.
        FieldSlot(column: .adjective, shift: 0,  width: 6, label: "state",
                  legalValues: Set(AuditState.allCases.map { Int64($0.rawValue) })),
        FieldSlot(column: .adjective, shift: 6,  width: 6, label: "sensitivity",
                  legalValues: Set(AuditSensitivity.allCases.map { Int64($0.rawValue) })),
        FieldSlot(column: .adjective, shift: 12, width: 6, label: "exportability",
                  legalValues: Set(AuditExportability.allCases.map { Int64($0.rawValue) })),
        FieldSlot(column: .adjective, shift: 18, width: 6, label: "trust",
                  legalValues: Set(AuditTrust.allCases.map { Int64($0.rawValue) })),
        // flags: a 3-bit bitset spanning adjective bits 24-26, any
        // value fits the width.
        //   bit 24 = state_extension     (cookbook §2.3; hint that the
        //            state field references a structured extension tier)
        //   bit 25 = lineage_clustering  (cookbook §2.3)
        //   bit 26 = dreaming_recalc_required (cookbook §2.3):
        //            worklist marker set by LocusKit's expunge (SubstrateLib's
        //            own expunge does not); no drain clears it.
        //            Known divergence (BUG K-628).
        // Per-bit meaning lives at the kit-level accessor (LocusKit's Drawer.dreamingRecalcRequired).
        // Bit 27 (sealed) is assigned to seal custody (cookbook § 2.3, § 5.8) and lies outside
        // the gate vocabulary (S-60): no basis slot covers it, so without a consumer union slot
        // there the gate neither validates, sets, clears nor checks it, and admit carries it from
        // `prior` as found (0 on capture). No code in either port writes it (BUG K-571).
        FieldSlot(column: .adjective, shift: 24, width: 3, label: "flags"),
    ]

    /// Consumer-contributed slots, frozen at instantiation.
    public let union: Set<FieldSlot>

    /// Fileprivate: only `VocabularyValidator.freeze` constructs a
    /// Vocabulary, so an unvalidated union cannot reach the gate.
    fileprivate init(validatedUnion: Set<FieldSlot>) { self.union = validatedUnion }

    /// Look up the declared slot at a given (column, shift, width), if
    /// any. A write must target a slot that exists exactly.
    public func slot(for target: FieldSlot) -> FieldSlot? {
        if let b = Vocabulary.basis.first(where: { $0.column == target.column && $0.shift == target.shift && $0.width == target.width }) {
            return b
        }
        return union.first(where: { $0.column == target.column && $0.shift == target.shift && $0.width == target.width })
    }
}

/// Validates a proposed consumer union and freezes it into a
/// `Vocabulary`, or rejects it. Run once, at instantiation, before any
/// data exists. A database that froze a corrupt vocabulary would be
/// lost, so this is where vocabulary corruption is caught.
public enum VocabularyValidator {

    public static func freeze(union proposed: Set<FieldSlot>) -> Result<Vocabulary, VocabularyError> {
        // 1. Each slot is width-sane and its enumerated values fit.
        for s in proposed {
            if s.width <= 0 || s.shift < 0 || s.shift + s.width > 64 {
                return .failure(.malformedWidth(s.label))
            }
            for v in s.legalValues where v < 0 || v >= s.capacity {
                return .failure(.valueExceedsWidth(s.label, v))
            }
        }
        // 2. No union slot collides with a basis slot (same column bits).
        for s in proposed {
            for b in Vocabulary.basis where b.column == s.column && (b.bitMask & s.bitMask) != 0 {
                return .failure(.basisCollision(s.label))
            }
        }
        // 3. No two union slots overlap within a column.
        let list = Array(proposed)
        for i in 0..<list.count {
            for j in (i + 1)..<list.count {
                let a = list[i], b = list[j]
                if a.column == b.column && (a.bitMask & b.bitMask) != 0 {
                    return .failure(.overlap(a.label, b.label))
                }
            }
        }
        return .success(Vocabulary(validatedUnion: proposed))
    }
}
