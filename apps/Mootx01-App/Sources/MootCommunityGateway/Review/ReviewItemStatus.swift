import Foundation

// MARK: - ReviewItemStatus

/// Whether the underlying estate record is settled or still awaiting a human
/// call. Modelled as an enum rather than an `isProposed` flag so the review
/// layer carries no boolean state (schema-invariants rule) and so a third
/// lifecycle tier can be added without changing existing call sites.
public enum ReviewItemStatus: String, Codable, Sendable, CaseIterable {
    /// A settled estate record — a confirmed tunnel, an active fact, a drawer.
    case recorded
    /// An agent-derived finding flagged unreviewed by the substrate (the
    /// contradiction lens marks these `[proposed (agent-derived, unreviewed)]`).
    /// Consumers surface these as needing a decision, not as established fact.
    case proposed
}
