import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

public extension Drawer {

    // ── Vague tier accessors (cookbook §2.4.2) ─────────────────────

    /// True when bit 20 of `operationalBitmap` is set, indicating this
    /// drawer is a consolidated vague item (cookbook §2.4.2).
    ///
    /// Vague items are returned by the default recall tier
    /// (`.recallTier(.currentAndVague)`) alongside ordinary drawers.
    /// Use `vagueRecall` to retrieve their constituents.
    var isVague: Bool {
        // Cookbook §2.4.2: is_vague at bit 20.
        featureFlags.contains(.isVague)
    }

    /// True when bit 21 of `operationalBitmap` is set, indicating this
    /// drawer has been absorbed into a vague item (cookbook §2.4.2).
    ///
    /// Drawers with this flag are excluded from the default recall tier
    /// (`.recallTier(.currentAndVague)`). They are reachable via the
    /// `vague_recall` two-hop verb or by passing `.recallTier(.all)`.
    var representedByVague: Bool {
        // Cookbook §2.4.2: represented_by_vague at bit 21.
        featureFlags.contains(.representedByVague)
    }

    /// The nesting depth of this drawer in the vague hierarchy,
    /// decoded from bits 22–23 of `operationalBitmap` (cookbook §2.4.2).
    ///
    /// - `0` — not a vague item (ordinary episodic drawer, or clear).
    /// - `1` — first-level vague item; constituents are ordinary drawers.
    /// - `2` — second-level vague item; at least one constituent is itself
    ///   a vague item. The spec caps depth at 2 — level-3 consolidation
    ///   is rejected.
    ///
    /// Wire: mask 0xC00000, shift 22, width 2. Value `0b11` (3) is
    /// reserved and treated as level 2 at read time.
    var vagueLevel: UInt8 {
        // Cookbook §2.4.2: vague_level at bits 22–23 (2-bit sub-field).
        let raw = UInt8(BitField.extractField(operationalBitmap, shift: 22, width: 2))
        return min(raw, 2)  // cap at 2: value 3 is reserved, treat as 2
    }
}
