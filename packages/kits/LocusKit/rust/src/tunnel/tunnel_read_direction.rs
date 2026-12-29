/// Which endpoint of a tunnel a batched read matches a drawer id against.
///
/// A read parameter, not a stored axis: it is distinct from
/// `tunnel_operational::TunnelDirection`, which decodes bits 0–2 of
/// `operational_bitmap` (directional / bidirectional / symmetric / hub).
/// `Outgoing` matches the drawer as the tunnel's source, `Incoming` as its
/// target, `Both` as either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TunnelReadDirection {
    /// The drawer is the tunnel's `source_drawer_id`.
    Outgoing,
    /// The drawer is the tunnel's `target_drawer_id`.
    Incoming,
    /// The drawer is either endpoint.
    Both,
}
