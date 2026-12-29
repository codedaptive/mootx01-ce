use crate::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};

/// Slots for the `capture` verb applied to a **tunnel** (a graph edge).
/// Per spec § 7.1 / § 7.8.3.
///
/// `capture` is legal on exactly two nouns — drawer and tunnel. The drawer
/// path uses `CaptureFrame`; this is the edge-shaped sibling: source +
/// target endpoints (wing + room + optional drawer id), a free-form
/// `label`, and the typed `kind`.
///
/// There are deliberately no content, lattice-anchor, or embedding slots,
/// and the three bitmaps are not exposed — standalone capture zero-inits
/// them, the same zero bitmaps the supersession cascade writes in
/// `DrawerStoreCore::add_drawer_with_cascade`. One tunnel shape, two
/// entry points.
#[derive(Debug, Clone)]
pub struct TunnelCaptureFrame {
    /// Wing of the source endpoint.
    pub source_wing: String,
    /// Room of the source endpoint.
    pub source_room: String,
    /// Drawer id at the source endpoint. `None` means "the room itself".
    pub source_drawer_id: Option<String>,
    /// Wing of the target endpoint.
    pub target_wing: String,
    /// Room of the target endpoint.
    pub target_room: String,
    /// Drawer id at the target endpoint. `None` means "the room itself".
    pub target_drawer_id: Option<String>,
    /// Free-form relationship label (matches `Tunnel.label`).
    pub label: String,
    /// Typed relationship kind. The `new` constructor defaults this to
    /// `TunnelKind::References`, matching `Tunnel`'s non-cascade default.
    pub kind: TunnelKind,
    /// Actor identifier written into the tunnel's `added_by` field.
    pub added_by: String,
    /// How this tunnel entered the substrate — user assertion, agent
    /// derivation, import path, sync replication, or schema migration.
    /// Encodes into bits 6–8 of the tunnel's `operational_bitmap` at
    /// capture (via `bit_field::write_field`; decoder is `TunnelOriginClass`
    /// in `tunnel_operational/tunnel_origin_class.rs`). Defaults to `UserExplicit` (raw 0).
    pub origin_class: TunnelOriginClass,
    /// Lifecycle state stamped at capture. Encodes into bits 3–5 of the
    /// tunnel's `operational_bitmap` (decoder is `TunnelLifecycle` in
    /// `tunnel_operational/tunnel_lifecycle.rs`). Defaults to `Active` (raw 0).
    /// `Proposed` is the agent-derived review state:
    /// the contradiction hunter captures `contradicts` tunnels as
    /// `Proposed` and `respond_to_tunnel` moves them to `Active`
    /// (accepted) or `Withdrawn` (rejected).
    pub lifecycle: TunnelLifecycle,
}
