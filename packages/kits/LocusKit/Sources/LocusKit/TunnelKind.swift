import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Relationship kind — the typed vocabulary for what one tunnel
/// asserts between source and target. Per spec Appendix A. Default
/// for new tunnels is `.references`; the supersession cascade in
/// `DrawerStore.addDrawerWithCascade` sets `.supersedes`.
public enum TunnelKind: Int, Sendable, Codable, CaseIterable {
    case supersedes = 0
    case references = 1
    case blocks = 2
    case validates = 3
    case contradicts = 4
    case derivesFrom = 5
    case covers = 6
    case elaborates = 7
    case respondsTo = 8
    /// Outline containment edge. Source is the child,
    /// target is the parent. One parent per child enforced in
    /// `addTunnel` (kit-level constraint, not a DB-level partial
    /// unique index). The companion `orderKey` on the
    /// Tunnel struct provides fractional-index sibling ordering.
    case parent = 9
}
