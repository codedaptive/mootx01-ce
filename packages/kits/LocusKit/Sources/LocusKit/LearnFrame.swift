import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - LearnFrame

/// Slots for the `learn` verb. Per spec § 7.8.2
/// (`LearnFrame { source, handle, mode, refreshPolicy }`).
///
/// `learn` brings an authoritative external reference into the estate. The
/// reference's genuine lattice anchor comes from `source` — a
/// `SourceCatalogEntry` carries the source's classified lattice position,
/// which every reference learned from it inherits. This is how `learn`
/// derives a real anchor instead of fabricating a sentinel from a bare
/// handle. The verb catalogs `source` durably (if not already present) and
/// writes a `LearnedReference` anchored to it.
public struct LearnFrame: Sendable {
    /// The source this reference is learned from. Carries the genuine
    /// lattice anchor the learned reference inherits. `Estate.learn`
    /// catalogs it (keyed by `source.handle`) if no entry exists yet.
    public var source: SourceCatalogEntry

    /// The reference handle — the URI / locator the learned reference
    /// points at. Distinct from `source.handle` (the source's own
    /// locator). Must be non-empty; `Estate.learn` rejects an empty handle
    /// with `LocusKitError.invalidContent`.
    public var handle: String

    /// Whether the reference is held by pointer (`.byReference`) or its
    /// content was ingested (`.byIngestion`). Encoded into the learned
    /// reference's operational bitmap (cookbook § 2.4 bit 12).
    public var mode: LearnMode

    /// How often the reference is re-grounded against its source. Encoded
    /// into the learned reference's operational bitmap (cookbook § 2.4
    /// bits 0–5).
    public var refreshPolicy: RefreshPolicy

    public init(
        source: SourceCatalogEntry,
        handle: String,
        mode: LearnMode = .byReference,
        refreshPolicy: RefreshPolicy = .weekly
    ) {
        self.source = source
        self.handle = handle
        self.mode = mode
        self.refreshPolicy = refreshPolicy
    }
}
