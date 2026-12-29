import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// The operational bits above the 12-bit feature region (bits 26–32).
public extension DrawerFeatureFlags {

    // ── Anomalous flag (anomalous-flag recall prefilter) ──

    /// Bit 26 — drawer is a low-cohesion outlier in its room, computed by
    /// the anomaly-flag maintenance sweep in GeniusLocusKit (LOCUSKIT_INTERFACE, Anomalous-flag write primitive).
    ///
    /// Set/cleared by `Estate.setAnomalousFlag` during the room-cohesion
    /// sweep: drawers whose shingle-similarity z-score against room peers
    /// falls below the anomaly threshold get this bit set; all others are
    /// cleared. Requires ≥ 3 drawers in the room for z-score stability.
    ///
    /// This is a DERIVED signal — the maintenance sweep owns it. Do NOT
    /// set this flag through belief-state or manual edit paths.
    ///
    /// NOTE: bit 26 is above the 12-bit feature-flags region (bits 12–23), so
    /// `featureFlags` never shows it; `hasFeatureFlag(.isAnomalous)` (a raw
    /// AND) does. `Drawer.isAnomalous` is the named accessor.
    ///
    /// Wire value: 1 << 26 = 67108864 (0x4000000).
    static let isAnomalous = DrawerFeatureFlags(rawValue: 1 << 26)

    // ── Span index flag (Encoder Rerank Program) ─────────────

    /// Bit 27 — at least one encoder span row exists in `vectors` under the
    /// ACTIVE encoder model for this row's current `content_hash`.
    ///
    /// Set by the span-encode duty (`Estate.setSpanIndexed`) after a
    /// successful `writeSpanVectors`. Cleared by every content write (the
    /// same statement that bumps `content_hash`, through
    /// `clearedOnContentWrite`) and by `EncoderModelStore.activate`, which
    /// clears it estate-wide so the duty re-encodes under the new model. A
    /// clear bit IS the duty's work-item predicate (`spanIndexDebtBatch`).
    ///
    /// NOTE: bit 27 is above the 12-bit feature-flags region (bits 12–23), so
    /// `featureFlags` never shows it; `hasFeatureFlag(.spanIndexed)` (a raw
    /// AND) does. `Drawer.isSpanIndexed` is the named accessor.
    ///
    /// Wire value: 1 << 27 = 134217728 (0x8000000).
    static let spanIndexed = DrawerFeatureFlags(rawValue: 1 << 27)

    /// Bit 28 — distilled fact extraction has settled for this drawer's
    /// current content under the active extractor recipe. A settled result
    /// may contain zero facts. Cleared by content writes and recipe activation.
    static let factsExtracted = DrawerFeatureFlags(rawValue: 1 << 28)

    /// Bit 29 — the active recipe rejected this drawer's current content (the
    /// extractor's output failed source grounding twice, or the request was
    /// invalid). Always set together with bit 28: a rejection is settled for
    /// the recipe, and the row is the rejected corpus for analysis. The
    /// checkpoint row keeps the reason. Cleared with bit 28 by content writes
    /// and recipe activation. Wire value: 1 << 29 = 536870912 (0x20000000).
    static let factsRejected = DrawerFeatureFlags(rawValue: 1 << 29)

    /// Bit 30 — vault-class drawer: captured by vault import
    /// (LOCUSKIT_SPEC § operationalBitmap bit 30).
    /// Written by VaultKit's `DrawerMapping` on every frame a
    /// vault import builds, and by the `mootx01 upgrade` vault-class step for
    /// drawers imported before. Its one reader is the Jev judge's sensitivity
    /// gate (GeniusLocusKit `FactQualificationWorkflow.sourceAccess`): a
    /// vault-class drawer's text never leaves the device for the cloud judge.
    ///
    /// Lifetime (grow-only): not in `clearedOnContentWrite`, so an edit keeps
    /// it; a gated operational write keeps a held bit and sets it on a stored
    /// row the vault-import rule matches (`mutateOperational`); branch,
    /// promote and merge copies keep it (`Drawer.captureFeatureFlags`); a
    /// consolidated (vague) drawer carries it when any input is vault-sourced
    /// (`Drawer.isVaultSourced`); sync carries it, the inbound seam never lets
    /// a peer clear a held mark and sets it on a drawer the rule matches
    /// (`InboundDeviceLocalBits`). It has its own write-gate vocabulary slot
    /// (`vault_class`), so the sealed capture event records it.
    ///
    /// NOTE: bit 30 is above the 12-bit feature-flags region (bits 12–23), so
    /// `featureFlags` never shows it; `hasFeatureFlag(.isVaultClass)` (a raw
    /// AND) does. `Drawer.isVaultClass` is the named accessor. A drawer that
    /// matches the vault-import rule without this bit (`VaultImportRule`) is
    /// vault-class to the Jev gate too.
    ///
    /// Wire value: 1 << 30 = 1073741824 (0x40000000).
    static let isVaultClass = DrawerFeatureFlags(rawValue: 1 << 30)

    /// Operational bit 31: the drawer was accepted at some point.
    /// LOCUSKIT_SPEC § S-3: a drawer that was ever accepted
    /// is never expunged, so contesting, superseding or withdrawing it does
    /// not open the erase. `expungeGated` reads this bit together with the
    /// row's audit trail, which covers rows accepted before the bit existed.
    ///
    /// Lifetime (sticky): the drawer state writer (`mutateState`) sets it, as
    /// a second write in the same gate admission, whenever the prior or the
    /// new state is accepted, so the sealed event records it. It has its own
    /// write-gate vocabulary slot (`ever_accepted`,
    /// `LocusKitVocabulary.everAcceptedSlot`), and a gated operational write
    /// (`mutateOperational`) writes a held bit back as 1. It is not in
    /// `clearedOnContentWrite` (an edit keeps it) nor in `captureMask` (a copy
    /// is a new row that was never accepted). Sync carries it: the inbound seam
    /// keeps a held bit and sets it on a drawer whose incoming or stored state
    /// is accepted (`InboundDeviceLocalBits`).
    ///
    /// NOTE: outside the 12-23 region; `Drawer.wasEverAccepted` reads it.
    ///
    /// Wire value: 1 << 31 = 2147483648 (0x80000000).
    static let everAccepted = DrawerFeatureFlags(rawValue: 1 << 31)

    static let subjectNotSubject = DrawerFeatureFlags(rawValue: 1 << 32)
}
