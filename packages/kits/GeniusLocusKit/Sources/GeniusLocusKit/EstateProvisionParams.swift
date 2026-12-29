import Foundation

// EstateProvisionParams.swift — Types for GLK composition-aware estate provisioning.
//
// The provision path is the GLK-owned creation route. Where `open(storage:owner:)`
// admits an already-created estate, `provision(...)` creates and opens a new
// estate, wires all sub-stores the chosen kind requires, and registers the
// estate with the kit in one atomic call.
//
// The provisioning types each sit in their own file: EstateKind.swift (which
// sub-stores the estate requires), EstateProvisionParams.swift (the creation
// parameters the GUI collects), EstateLifetime.swift, SyncMode.swift and
// EstateMountState.swift (the per-estate mount lifecycle state).

// MARK: - EstateProvisionParams

/// Parameters that fully describe a new estate being provisioned through GLK.
///
/// Collected by the moot-mgr admin plane GUI (GENIUSLOCUSKIT_SPEC § PROVISION)
/// and passed verbatim to `GeniusLocusKit.provision(...)`. The caller owns
/// backend construction (storage instances); GLK owns manifest population and
/// sub-store wiring.
///
/// All fields correspond directly to existing manifest keys in `ManifestKey`
/// and `ManifestValues` — no new manifest schema is introduced. The `kind`
/// field maps to a prefix on `frameworkProfile` so it round-trips through the
/// manifest on re-open.
public struct EstateProvisionParams: Sendable {

    /// The human-readable name for the new estate. Written to the manifest's
    /// `estate_name` row. Non-empty; the caller must validate before passing.
    public let estateName: String

    /// Composition kind. Determines which sub-stores GLK provisions and wires.
    public let kind: EstateKind

    /// Zoom-window lower bound (UDC lattice address). Written to
    /// `zoom_window_low`. Must be <= `zoomWindowHigh`.
    public let zoomWindowLow: Int

    /// Zoom-window upper bound. Written to `zoom_window_high`.
    public let zoomWindowHigh: Int

    /// Framework profile name (taxonomy Layer 3: e.g. "PersonalLifeMgmt",
    /// "KnowledgeWork", "CreativeWork"). Written to `framework_profile` as
    /// a kind-prefixed composite so the profile and kind round-trip together.
    ///
    /// The stored value is `"<kind.rawValue>:<frameworkProfile>"`, e.g.
    /// `"GLK:KnowledgeWork"`. The prefix encodes kind so re-opens can
    /// reconstruct the wiring without a separate manifest key.
    public let frameworkProfile: String

    /// Sync mode for ConvergenceKit. Recorded in manifest's `active_storage_mode`
    /// bitmap field via the existing mode encoding.
    public let syncMode: SyncMode

    /// Key-material lifetime for this estate. Defaults to `.durable` so all
    /// existing callers are unchanged. Pass `.ephemeral` for test loops and
    /// agent-driven test harnesses that need SQLite persistence semantics with
    /// zero Keychain residue (see `EstateLifetime` for the full contract).
    public let lifetime: EstateLifetime

    /// Memberwise initialiser.
    ///
    /// - Parameters:
    ///   - estateName: Non-empty display name.
    ///   - kind: Composition kind (`.glk`, `.corpusOnly`, `.locusOnly`).
    ///   - zoomWindowLow: UDC lattice lower bound. Must be <= zoomWindowHigh.
    ///   - zoomWindowHigh: UDC lattice upper bound.
    ///   - frameworkProfile: Framework profile name (unqualified; GLK adds the kind prefix when writing).
    ///   - syncMode: ConvergenceKit sync mode.
    ///   - lifetime: Key-material lifetime — `.durable` (default, Keychain-backed identity)
    ///     or `.ephemeral` (in-memory identity, no Keychain writes). See `EstateLifetime`.
    public init(
        estateName: String,
        kind: EstateKind,
        zoomWindowLow: Int,
        zoomWindowHigh: Int,
        frameworkProfile: String,
        syncMode: SyncMode,
        lifetime: EstateLifetime = .durable
    ) {
        self.estateName = estateName
        self.kind = kind
        self.zoomWindowLow = zoomWindowLow
        self.zoomWindowHigh = zoomWindowHigh
        self.frameworkProfile = frameworkProfile
        self.syncMode = syncMode
        self.lifetime = lifetime
    }
}
