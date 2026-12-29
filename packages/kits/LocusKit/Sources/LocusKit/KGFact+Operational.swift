import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// `KGFact` operational value types per
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 5.6.
///
/// Four typed axes plus three flags describe how a fact was extracted,
/// which judge decided it, how strongly it is asserted and whether the
/// user has reviewed it. They pack into the low 14 bits and bits 15-16 of
/// `KGFact.operationalBitmap`; bit 14 is the derived fact-vector index
/// signal, and bits 17-36 hold the fact's filed-access floor (bit 36 its per-field mark):
///
/// ```
/// bits 0–3   KGExtractorClass   (contiguous, 6 cases at raw 0…5)
/// bits 4–6   KGAssertionKind    (contiguous, 4 cases at raw 0…3)
/// bits 7–9   KGSpecificity      (scale-gapped, raws 0/2/4/6)
/// bits 10–12 KGConfidenceBand   (scale-gapped, raws 0/1/2/4/6)
/// bit  13    isCanonical        (1 bit, exclusive)
/// bit  14    factVectorsIndexed (derived signal; see below)
/// bit  15    isProvisional      (1 bit; contract 2.0.0 C17)
/// bit  16    isJudgedByJev      (1 bit; the cloud Jev judge decided the fact)
/// bit  17    accessFloorRecorded (1 bit; bits 18-35 hold the floor)
/// bits 18–35 accessFloor        (per-field floor, adjective bits 6-23 shifted
///                               left 12; an unfloored field holds its laxest value)
/// bit  36    accessFloorPerField (1 bit; floor final, treated per field; never re-derived;
///                               recorded per field or conservatively marked whole by upgrade
///                               when sourceDrawerID is empty or names no drawer row)
/// bits 37–62 reserved; bit 63 is never assigned
/// ```
///
/// Pattern mirrors `Drawer+AdjectiveAccessors.swift` and `TunnelOperational.swift`:
/// named-enum accessors decode each axis from a single Int64 column
/// with a safe fallback to the zero case when an unrecognised raw
/// value appears (including the intentional scale-gap sentinels —
/// raws 1, 3, 5 for specificity; raws 3, 5 for confidence band).

// MARK: - KGFact accessors

// Layout per spec § 5.6 (low-to-high):
//   bits 0–3   KGExtractorClass   (4 bits, contiguous, 6 cases)
//   bits 4–6   KGAssertionKind    (3 bits, contiguous, 4 cases)
//   bits 7–9   KGSpecificity      (3 bits, scale-gapped, raws 0/2/4/6)
//   bits 10–12 KGConfidenceBand   (3 bits, scale-gapped, raws 0/1/2/4/6)
//   bit  13    isCanonical        (1 bit; 0 = local, 1 = canonical_to_estate)
//   bit  14    factVectorsIndexed (derived signal, written outside the gate)
//   bit  15    isProvisional      (1 bit; 1 = extracted, awaiting the user's accept or decline)
//   bit  16    isJudgedByJev      (1 bit; 1 = the Jev judge decided it, 0 = the local judge or none)
//   bit  17    accessFloorRecorded (1 bit; 1 = bits 18-35 hold the fact's filed-access floor)
//   bits 18–35 accessFloor        (18 bits: sensitivity 18-23, exportability 24-29, trust 30-35;
//                                  a field with no floor holds its laxest value: 0, public 32, 0)
//   bit  36    accessFloorPerField (1 bit; 1 = floor final, treated per field; never re-derived;
//                                  recorded per field or conservatively marked whole by upgrade
//                                  when sourceDrawerID is empty or names no drawer row;
//                                  0 with bit 17 set = recorded whole: the
//                                  `mootx01 upgrade` lax repair re-derives it once
//                                  when a source is held; with no source held it
//                                  only sets this bit, keeping the fields as stored)
//   bits 37–62 reserved; bit 63 is never assigned (sign bit)
// ASSIGNED BITS — never change a value, never reuse a position. Next free: 37.
// Unknown raw values fall back to the zero case of each axis. The `Drawer`
// adjective accessors in `Drawer+AdjectiveAccessors.swift` do not share this rule: they read
// an undeclared state as `.rejected` and an undeclared sensitivity as `.secret`.
public extension KGFact {

    /// Bit 14 — the fact's two span-store vectors (subject half at
    /// `vector_index` 0, body half at 1) exist in SynapseKit's `vectors`
    /// table under the ACTIVE encoder model.
    ///
    /// The fact twin of drawer bit 27 (`DrawerFeatureFlags.spanIndexed`).
    /// Set by `DrawerStore.setFactVectorsIndexed(factID:indexed:)` after the
    /// two rows are written (the capture verb inline, or the span-encode
    /// duty's fact batch). Cleared on every active fact by
    /// `EncoderModelStore.activate`, so the duty re-encodes under the new
    /// model. Never set on insert: `DrawerStore` masks it off every inserted
    /// row, because a row that has just been written has no vectors yet.
    ///
    /// On a RETIRED fact the bit means "span vectors may still exist and must
    /// be deleted": every retire in `DrawerStore` (`withdrawKGFact`, the
    /// extraction publication's replacement retire) sets it on the retired
    /// row, and the retire verb or the span-encode duty's sweep clears it
    /// once the rows are deleted under every encoder lane.
    ///
    /// Two debt predicates read it: an ACTIVE fact with the bit clear owes
    /// its vectors (`factVectorDebtBatch`); a RETIRED fact with the bit set
    /// still has rows to delete (`retiredFactVectorHolders`).
    ///
    /// Like drawer bits 26/27 this is a derived-signal bit written by a
    /// direct bitmap update, not through `AuditGate`. It sits inside the
    /// write-gate vocabulary's `feature_flags` bitset slot (operational bits
    /// 12–23, no enumerated values), so a later gated write on the fact — the
    /// withdrawal's `.retract` — admits a prior bitmap that carries it.
    ///
    /// Wire value: 1 << 14 = 16384 (0x4000). Never reuse this position.
    static let factVectorsIndexedFlag: Int64 = 1 << 14

    /// Decode bit 14 of `operationalBitmap`: true when the fact's two span
    /// vectors are stored under the active encoder model. Read-only because
    /// `KGFact` is an immutable value; the bit is written by
    /// `DrawerStore.setFactVectorsIndexed(factID:indexed:)`.
    var isFactVectorsIndexed: Bool {
        operationalBitmap & KGFact.factVectorsIndexedFlag != 0
    }
}
