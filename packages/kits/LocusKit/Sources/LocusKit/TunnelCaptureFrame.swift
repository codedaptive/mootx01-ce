import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - TunnelCaptureFrame

/// Slots for the `capture` verb applied to a **tunnel** (a graph edge).
/// Per spec § 7.1 / § 7.8.3.
///
/// `capture` is legal on exactly two nouns — drawer and tunnel
/// (AriaLexiconLib `Acceptance.swift`). The drawer path uses
/// `CaptureFrame`; this is the edge-shaped sibling. A tunnel links two
/// locations, so the frame carries source + target endpoints (wing + room
/// + optional drawer id), a free-form `label`, and the typed `kind`.
///
/// There are deliberately no content, lattice-anchor, or embedding slots:
/// a tunnel row stores no content blob, the `tunnels` table has no
/// lattice-anchor columns (the endpoint drawers carry the anchors), and a
/// tunnel has no embedding. The adjective and provenance bitmaps are not
/// exposed; standalone capture initialises them to 0. The operational
/// bitmap exposes `originClass` (bits 6–8), written by
/// `Estate.capture(_:now:)` (Estate+CaptureTunnel.swift) via `BitField.writeField`.
/// Defaults to `.userExplicit` (raw 0), so a caller that omits it writes a
/// zero operational bitmap. One tunnel shape, two entry points (standalone
/// capture and the supersession cascade in `DrawerStore.addDrawerWithCascade`).
public struct TunnelCaptureFrame: Sendable {
    /// Wing of the source endpoint.
    public var sourceWing: String
    /// Room of the source endpoint.
    public var sourceRoom: String
    /// Drawer id at the source endpoint. Nil means "the room itself".
    public var sourceDrawerId: String?
    /// Wing of the target endpoint.
    public var targetWing: String
    /// Room of the target endpoint.
    public var targetRoom: String
    /// Drawer id at the target endpoint. Nil means "the room itself".
    public var targetDrawerId: String?
    /// Free-form relationship label. Domain-specific; not validated
    /// against a closed catalogue (matches `Tunnel.label`).
    public var label: String
    /// Typed relationship kind from the closed vocabulary. Defaults to
    /// `.references` — the same default `Tunnel`'s designated initializer
    /// uses for non-cascade tunnels.
    public var kind: TunnelKind
    /// Actor identifier written into the tunnel's `addedBy` field.
    public var addedBy: String
    /// How this tunnel entered the substrate — user assertion, agent
    /// derivation, import path, sync replication, or schema migration.
    /// Encodes into bits 6–8 of the tunnel's `operationalBitmap` at
    /// capture (via `BitField.writeField`; decoder is `TunnelOriginClass`
    /// in `TunnelOperational.swift`). Defaults to `.userExplicit` (raw 0),
    /// so a caller that omits it writes a zero operational bitmap.
    public var originClass: TunnelOriginClass
    /// Lifecycle state stamped at capture. Encodes into bits 3–5 of the
    /// tunnel's `operationalBitmap` (decoder is `TunnelLifecycle` in
    /// `TunnelOperational.swift`). Defaults to `.active` (raw 0), so a caller
    /// that omits it writes a zero operational bitmap. `.proposed` is the
    /// agent-derived review state:
    /// the contradiction hunter captures `contradicts` tunnels as
    /// `.proposed` and `respondToTunnel` moves them to `.active`
    /// (accepted) or `.withdrawn` (rejected).
    public var lifecycle: TunnelLifecycle

    public init(
        sourceWing: String,
        sourceRoom: String,
        targetWing: String,
        targetRoom: String,
        label: String,
        addedBy: String,
        sourceDrawerId: String? = nil,
        targetDrawerId: String? = nil,
        kind: TunnelKind = .references,
        originClass: TunnelOriginClass = .userExplicit,
        lifecycle: TunnelLifecycle = .active
    ) {
        self.sourceWing = sourceWing
        self.sourceRoom = sourceRoom
        self.sourceDrawerId = sourceDrawerId
        self.targetWing = targetWing
        self.targetRoom = targetRoom
        self.targetDrawerId = targetDrawerId
        self.label = label
        self.kind = kind
        self.addedBy = addedBy
        self.originClass = originClass
        self.lifecycle = lifecycle
    }
}
