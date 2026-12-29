// LocusKitVocabulary.swift
//
// LocusKit's contribution to the substrate write-gate vocabulary: the
// operational and provenance field slots a drawer estate declares, with
// their legal value sets per cookbook §2.4 / §2.5. The substrate basis
// (state / sensitivity / exportability / trust / flags, all in the
// adjective column) is supplied by the gate itself, not here — so this
// is purely the consumer union. Frozen once at estate open via
// `VocabularyValidator.freeze`; the frozen `Vocabulary` is what
// `AuditGate.admit` checks writes submitted to it against.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public enum LocusKitVocabulary {

    /// The ever-accepted mark, operational bit 31 (`DrawerFeatureFlags.everAccepted`,
    /// LOCUSKIT_SPEC § operationalBitmap bit 31). Named so the drawer state
    /// writer and `gatedColumnWrite` address the same declared slot.
    public static let everAcceptedSlot = FieldSlot(column: .operational, shift: 31, width: 1, label: "ever_accepted")

    /// Operational + provenance slots. Bitset/flag fields carry no
    /// enumerated value set (any value fits the width); enumerated fields
    /// carry exactly their cookbook raws so the gate refuses any other.
    public static let unionSlots: Set<FieldSlot> = [
        // operational bitmap (DrawerOperational, cookbook §2.4)
        FieldSlot(column: .operational, shift: 0,  width: 6,  label: "capture_channel",
                  legalValues: [0, 1, 2, 3, 4, 5]),
        FieldSlot(column: .operational, shift: 6,  width: 6,  label: "content_kind",
                  legalValues: [0, 1, 2, 3, 4, 5, 6, 7]),  // 7 = .dataset
        FieldSlot(column: .operational, shift: 12, width: 12, label: "feature_flags"),       // bitset
        FieldSlot(column: .operational, shift: 24, width: 1,  label: "state_extension"),     // flag
        FieldSlot(column: .operational, shift: 25, width: 1,  label: "lineage_clustering"),  // flag
        // Bits 26 (isAnomalous), 27 (spanIndexed), 28 (factsExtracted) and 29
        // (factsRejected) are derived-signal bits their maintenance paths
        // write through direct bitmap updates, outside the write gate; they
        // carry no vocabulary slot.
        // Bit 30 (isVaultClass) is set at capture from the frame, so it has a
        // slot: the sealed capture event records the vault-class mark, and a
        // gated operational write addresses it like any declared field.
        FieldSlot(column: .operational, shift: 30, width: 1,  label: "vault_class"),         // flag
        // Bit 31 (everAccepted) is set by the drawer state writer as a second
        // write in the same admit (LOCUSKIT_SPEC § S-3 protects the row), so the
        // sealed event records it. Sticky: gatedColumnWrite writes a held bit
        // 31 back as 1, as it does bit 30.
        everAcceptedSlot,
        // provenance bitmap (Provenance, cookbook §2.5)
        FieldSlot(column: .provenance, shift: 0,  width: 6, label: "source_type",
                  legalValues: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        FieldSlot(column: .provenance, shift: 6,  width: 6, label: "channel",
                  legalValues: [0, 1, 2, 3, 4, 5, 6, 7, 8, 15, 16]),
        FieldSlot(column: .provenance, shift: 12, width: 6, label: "prov_capture_channel",
                  legalValues: [0, 1, 2, 3, 4, 5]),
        FieldSlot(column: .provenance, shift: 18, width: 6, label: "confirmation",
                  legalValues: [0, 1, 2, 3, 4]),
        FieldSlot(column: .provenance, shift: 24, width: 6, label: "confidence",
                  legalValues: [0, 16, 32, 48, 56]),
        FieldSlot(column: .provenance, shift: 30, width: 6, label: "sensitivity_at_capture",
                  legalValues: [0, 16, 32, 48]),
        FieldSlot(column: .provenance, shift: 36, width: 6, label: "enrichment_status",
                  legalValues: [0, 1, 2, 3, 4]),
    ]

    /// Freeze the union into a `Vocabulary` for arming the gate. Static and
    /// known-valid, so this succeeds; the open sequence calls it and arms
    /// the gate with the result before admitting any write.
    public static func frozen() -> Result<Vocabulary, VocabularyError> {
        VocabularyValidator.freeze(union: unionSlots)
    }
}
