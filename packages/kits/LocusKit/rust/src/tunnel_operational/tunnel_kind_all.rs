use super::TunnelKind;

impl TunnelKind {
    /// Every kind, in raw-value order. A store read that must use the
    /// compound `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)`
    /// indexes names every kind so the planner can seek the index for a
    /// source or target drawer alone.
    pub const ALL: [TunnelKind; 10] = [
        TunnelKind::Supersedes, TunnelKind::References, TunnelKind::Blocks, TunnelKind::Validates, TunnelKind::Contradicts, TunnelKind::DerivesFrom, TunnelKind::Covers, TunnelKind::Elaborates, TunnelKind::RespondsTo, TunnelKind::Parent,
    ];
}
