import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Drawer accessors

/// The operational bitmap's fields (cookbook §2.4; layout in
/// DrawerOperational.swift).
public extension Drawer {

    /// Decode bits 0–5 of `operationalBitmap` as a `CaptureChannel`.
    /// Returns `.typed` for unrecognised raw values — typed input is
    /// the neutral default channel for content of unknown origin.
    /// Cookbook §2.4 6-bit field.
    var captureChannel: CaptureChannel {
        // Cookbook §2.4: capture_channel at bits 0–5.
        CaptureChannel(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 6))) ?? .typed
    }

    /// Decode bits 6–11 of `operationalBitmap` as a `ContentKind`.
    /// Returns `.prose` for unrecognised raw values — prose is the
    /// neutral default kind for unstructured text. Cookbook §2.4 6-bit field.
    var contentKind: ContentKind {
        // Cookbook §2.4: content_kind at bits 6–11.
        ContentKind(rawValue: Int(BitField.extractField(operationalBitmap, shift: 6, width: 6))) ?? .prose
    }

    /// Decode bits 12–23 of `operationalBitmap` as a
    /// `DrawerFeatureFlags` set. The mask `0xFFF000` selects the
    /// 12-bit feature region. Set members sit at their bitmap positions,
    /// so the OptionSet's `rawValue` is the same Int64 region. Cookbook §2.4.
    var featureFlags: DrawerFeatureFlags {
        // Cookbook §2.4: feature_flags occupy bits 12–23. The OptionSet's
        // rawValues are already pre-shifted (e.g. `1 << 12`), so the 12-bit
        // field is extracted and shifted back to its native position.
        DrawerFeatureFlags(rawValue: BitField.extractField(operationalBitmap, shift: 12, width: 12) << 12)
    }

    /// True when every bit of `flag` is set in the operational bitmap: a raw
    /// AND over the whole bitmap, so it answers for any bit, inside the
    /// feature region (12-23) or outside it (bit 26, 27, 30 and the rest),
    /// the same way the bitmap evaluator reads bits
    /// (LOCUSKIT_SPEC § operationalBitmap bit 30). `featureFlags` stays
    /// masked to bits 12-23.
    func hasFeatureFlag(_ flag: DrawerFeatureFlags) -> Bool {
        operationalBitmap & flag.rawValue == flag.rawValue
    }

    /// True when bit 19 of `operationalBitmap` is set. No writer sets the
    /// bit at schema v19 (see `DrawerFeatureFlags.hasCurrentRepresentation`);
    /// rows written before v19 may still carry it.
    var hasCurrentRepresentation: Bool {
        // Cookbook §2.4.1: has_current_representation at bit 19.
        featureFlags.contains(.hasCurrentRepresentation)
    }
}
