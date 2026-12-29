/// Relationship kind — the typed vocabulary for what one tunnel
/// asserts between source and target. Per spec Appendix A. The default
/// for new tunnels is `References`; the supersession cascade
/// (`add_drawer_with_cascade`) sets `Supersedes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum TunnelKind {
    Supersedes = 0,
    References = 1,
    Blocks = 2,
    Validates = 3,
    Contradicts = 4,
    DerivesFrom = 5,
    Covers = 6,
    Elaborates = 7,
    RespondsTo = 8,
    /// Outline containment edge. Source is the child,
    /// target is the parent. One parent per child enforced in
    /// `add_tunnel` (kit-level constraint, not a DB-level partial
    /// unique index). The companion `order_key` on the Tunnel
    /// struct provides fractional-index sibling ordering.
    Parent = 9,
}
