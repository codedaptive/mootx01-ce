import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Compiles a `RecallFrame.filterChain` into the bitmap operator
/// primitives and evaluates it against drawer rows. Per spec § 7.9.
///
/// The evaluator runs a four-stage pipeline against the row set
/// `Estate.recall` hands it:
///
/// 1. Default insertion (§ 7.9.5) — prepend implicit filters for
///    state (`.currentlyBelieve`), trust (`.trustworthy`), and
///    sensitivity (`.sensitivityAtMost(.elevated)`) when the caller
///    did not constrain those concerns. Confirmation is not defaulted:
///    unconfirmed captures are recallable unless the caller explicitly
///    asks for `.userConfirmed`. Tombstone exclusion is always
///    enforced and is independent of the chain (`State.tombstoned`
///    raw 33 is rejected at the bitmap tier).
/// 2. Bitmap-tier evaluation (§ 7.9.2 / § 7.9.3) — each Filter case
///    compiles to a predicate over `(adjectiveBitmap,
///    operationalBitmap, provenance)` and is applied via
///    `andMask` / `thresholdCompare` / `shiftExtract`. Historical
///    reconstruction folds the row's audit log via
///    `AuditLogFold.projectStateAt` (cookbook § 5.3) when
///    `frame.asOf` is non-nil; state is keyed on HLC.
/// 3. Structured tier (§ 7.9.4 step 3) — `.inRoom`, `.inWing`,
///    `.lineageID`, `.createdAfter`, `.createdBefore`, `.eventAfter`,
///    `.eventBefore`, `.latticeAnchor`, `.latticeUnder`,
///    `.wikidataConcept`.
/// 4. Content tier (§ 7.9.4 step 4) — `.contentMatches` via
///    `localizedCaseInsensitiveContains`.
///
/// Fingerprint pruning (§ 7.9.4 step 1) runs ahead of these tiers in
/// the recall path. `containerSurvives` tests the chain's set-bit
/// filters against a container's OR fingerprint (spec § 11.5), so a
/// container whose fingerprint lacks a required bit is dropped before
/// its rows are fetched. The test is sound, it never drops a container
/// holding a match, and conservative, it prunes only on set-bit
/// filters such as `.hasFeatureFlag`; threshold filters cannot prune
/// through an OR and fall through to the per-row scan.
///
/// Entry point: `BitmapEvaluator.evaluate(frame:drawers:store:)`.
///
/// Public callers normally reach this pipeline through `Estate.recall(_:now:)` in
/// `Estate+recall.swift`; the evaluator result (`BitmapEvaluationResult`) is also
/// available to composition layers that need the count withheld by the default
/// sensitivity ceiling.
public struct BitmapEvaluator {

    // MARK: - Packed provenance layout constants
    //
    // Mirrors the accessor decoders on `Drawer` exactly. These constants
    // are deliberately not public (internal, so the evaluator's other
    // files can read them) — the evaluator's translation
    // table, not part of the public surface. A schema bump (`bitmap_layout_version`)
    // moves them in lock-step with the per-axis accessors.

    // Adjective bitmap (`Drawer.adjectiveBitmap`, cookbook §2.3).
    // Six-bit fields per I-15.
    static let adjStateMask:       Int64 = 0x3F          // bits 0–5
    static let adjStateShift:      Int   = 0
    static let adjSensMask:        Int64 = 0x3F << 6     // 0xFC0,  bits 6–11
    static let adjSensShift:       Int   = 6
    static let adjExportMask:      Int64 = 0x3F << 12    // 0x3F000, bits 12–17
    static let adjExportShift:     Int   = 12
    static let adjTrustMask:       Int64 = 0x3F << 18    // 0xFC0000, bits 18–23
    static let adjTrustShift:      Int   = 18

    // State clusters per cookbook §2.3. The cluster of a state is
    // `(state >> 4) & 0x3`: 0 = Cluster A (active / pending / contested /
    // accepted), 1 = Cluster B (superseded / decayed / withdrawn / expired),
    // 2 = Cluster C (rejected / tombstoned).
    //
    // A cluster is its DECLARED raws (`DeclaredStateRaws`), not the cluster bits
    // alone. Undeclared raws 4-15, 20-31 and 34-63 carry the bits of a cluster
    // and must match none of them, so an unknown row is never read as currently
    // believed or as knew past. The typed accessor `Drawer.state` reads the same
    // raw as `.rejected`, which is outside the live set. The terminal set
    // (`DeclaredStateRaws.terminal`) is rejected (32) alone: the tombstone (33)
    // never reaches a cluster filter, because `evaluateBitmapTier` drops it first.
    static let stateTombstone:     Int64 = 33     // State.tombstoned.rawValue per cookbook §2.3

    // Trust threshold (§ 6.4): `trust < 4` is trustworthy
    // (verbatim / observed / imported / canonical). Trust raws are contiguous
    // (cookbook §2.3), so a raw threshold is valid.
    static let trustThreshold:     Int64 = 4

    // Provenance bitmap (`Drawer.provenance`, cookbook §2.5): 6-bit fields.
    // The evaluator does not read bits 12–17, 30–35 or 36–41 (the Drawer accessors in
    // Drawer+ProvenanceAccessors.swift decode them); the constants below cover the other fields.
    static let provSourceMask:     Int64 = 0x3F          // bits 0–5
    static let provSourceShift:    Int   = 0
    static let provChannelMask:    Int64 = 0xFC0         // bits 6–11
    static let provChannelShift:   Int   = 6
    static let provConfirmMask:    Int64 = 0xFC0000      // bits 18–23
    static let provConfirmShift:   Int   = 18
    static let provConfidenceMask: Int64 = 0x3F000000    // bits 24–29
    static let provConfidenceShift: Int  = 24
    // Confirmation threshold for `.userConfirmed` (cookbook §9.4):
    // confirmation >= userConfirmed (raw 1 per cookbook §2.5).
    // Filters out unconfirmed=0 only; passes user/automated/peer/actuator.
    static let provUserConfirmed:  Int64 = 1

    // Operational bitmap (`Drawer.operationalBitmap`, cookbook §2.4): 6-bit fields.
    static let opChannelMask:      Int64 = 0x3F      // bits 0–5
    static let opChannelShift:     Int   = 0
    static let opContentKindMask:  Int64 = 0xFC0     // bits 6–11
    static let opContentKindShift: Int   = 6

}
