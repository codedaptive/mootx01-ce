// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Tunnel fields for the audited writers (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire).
/// Kept separate from the drawer union: their operational axes overlap in
/// position but not meaning. The gate supplies the adjective basis.
internal enum TunnelAuditVocabulary {
    static let retiredSlot = FieldSlot(column: .operational, shift: 13, width: 1, label: "is_retired")

    static let unionSlots: Set<FieldSlot> = [
        FieldSlot(column: .operational, shift: 0, width: 3, label: "direction",
                  legalValues: [0, 1, 2, 3]),
        FieldSlot(column: .operational, shift: 3, width: 3, label: "lifecycle",
                  legalValues: [0, 1, 2, 3]),
        FieldSlot(column: .operational, shift: 6, width: 3, label: "origin_class",
                  legalValues: [0, 1, 2, 3, 4]),
        FieldSlot(column: .operational, shift: 9, width: 3, label: "strength",
                  legalValues: [0, 2, 4, 6]),
        FieldSlot(column: .operational, shift: 12, width: 1, label: "has_inverse"),
        retiredSlot,
        FieldSlot(column: .operational, shift: 14, width: 1, label: "is_endorsed"),
        FieldSlot(column: .operational, shift: 15, width: 1, label: "is_contested"),
        FieldSlot(column: .provenance, shift: 0, width: 1, label: "is_dreamed"),
    ]

    static let frozen = VocabularyValidator.freeze(union: unionSlots)
    static let slots = Vocabulary.basis.union(unionSlots).sorted {
        ($0.column.rawValue, $0.shift) < ($1.column.rawValue, $1.shift)
    }
}
