import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - HydrationLevel

/// How much of a row to include in a recall response. Per spec § 7.3.
public enum HydrationLevel: Sendable {
    /// Emit the loaded row unchanged; ordering may read tied bodies separately.
    case structured
    /// All rungs hydrated on demand.
    case full
    /// Bitmap columns only — the lightest tier.
    case bitmapOnly
}
