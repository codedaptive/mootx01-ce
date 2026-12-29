import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// The operational bitmap's single-bit flags outside the feature region
/// (bits 24–31; layout in DrawerOperational.swift).
public extension Drawer {

    /// True when bit 24 of `operationalBitmap` is set, indicating the
    /// adjective state field has overflowed its 6-bit allotment per
    /// cookbook §2.9 (state-extension growth budget). The flag is
    /// specific to the state field only; other bitmap fields use their
    /// own reserved-bit growth budgets rather than this flag.
    var stateExtensionActive: Bool {
        // Cookbook §2.4 bit 24: state_extension flag.
        BitField.extractFlag(operationalBitmap, bit: 24)
    }

    /// True when bit 25 of `operationalBitmap` is set, indicating the
    /// drawer belongs to a lineage cluster per cookbook §2.4.
    /// Used by the federation / cross-tier replication paths to opt
    /// rows into clustered transport.
    var lineageClusteringActive: Bool {
        // Cookbook §2.4 bit 25: lineage_clustering flag.
        BitField.extractFlag(operationalBitmap, bit: 25)
    }

    // ── Anomalous flag (bit 26, anomalous-flag recall prefilter) ───────

    /// True when bit 26 of `operationalBitmap` is set, indicating this
    /// drawer is a low-cohesion outlier in its room (cookbook §2.4, LOCUSKIT_INTERFACE, Anomalous-flag write primitive).
    ///
    /// Computed and maintained by GeniusLocusKit's anomaly-flag sweep:
    /// the sweep scores each drawer's mean shingle-similarity to its room
    /// peers, computes z-scores, and sets this flag on negative-z-score
    /// outliers. Rooms with fewer than 3 drawers are skipped.
    ///
    /// Callers filtering on anomaly status should use this accessor
    /// rather than `featureFlags.contains(.isAnomalous)` — bit 26 is
    /// above the 12-bit feature-flags region (bits 12–23) and will not
    /// appear in the `featureFlags` OptionSet.
    ///
    /// Wire: `operationalBitmap & (1 << 26) != 0`.
    var isAnomalous: Bool {
        // Cookbook §2.4 bit 26: anomalous flag (LOCUSKIT_INTERFACE, Anomalous-flag write primitive). Reads the raw
        // bitmap directly because bit 26 is outside the featureFlags region.
        operationalBitmap & DrawerFeatureFlags.isAnomalous.rawValue != 0
    }

    /// True when bit 27 of `operationalBitmap` is set: encoder span rows
    /// exist under the active model for this row's current content. Reads
    /// the raw bitmap because bit 27 is outside the `featureFlags` region.
    var isSpanIndexed: Bool {
        operationalBitmap & DrawerFeatureFlags.spanIndexed.rawValue != 0
    }

    /// True when bit 29 is set: the active recipe rejected the current
    /// content, and the rejection is settled (bit 28 is set with it).
    var areFactsRejected: Bool {
        operationalBitmap & DrawerFeatureFlags.factsRejected.rawValue != 0
    }

    /// True when bit 28 is set: fact extraction has settled for the current
    /// content under the active recipe, and may have produced zero facts.
    var areFactsExtracted: Bool {
        operationalBitmap & DrawerFeatureFlags.factsExtracted.rawValue != 0
    }

    /// True when bit 30 of `operationalBitmap` is set: the drawer was captured
    /// by vault import (or copied or consolidated from one). Reads the raw
    /// bitmap because bit 30 is outside the `featureFlags` region.
    var isVaultClass: Bool {
        operationalBitmap & DrawerFeatureFlags.isVaultClass.rawValue != 0
    }

    /// True when bit 31 of `operationalBitmap` is set: the drawer was accepted
    /// at some point, so `expungeGated` refuses it (S-3). Reads the
    /// raw bitmap because bit 31 is outside the `featureFlags` region.
    var wasEverAccepted: Bool {
        operationalBitmap & DrawerFeatureFlags.everAccepted.rawValue != 0
    }

    /// The operational bits a copy of this drawer carries into its new
    /// `CaptureFrame.featureFlags`: the feature region plus the vault-class
    /// bit (`DrawerFeatureFlags.captureMask`). Branch, promote and merge read
    /// this, never `featureFlags`, so a copied vault drawer stays vault-class.
    var captureFeatureFlags: DrawerFeatureFlags {
        DrawerFeatureFlags(rawValue: operationalBitmap & DrawerFeatureFlags.captureMask)
    }

}
