// CommunityReviewEngine+OfferedActionDrawers.swift
//
// The drawers whose review-mark actions a session offers. Session generation
// builds its actions from them, and the coordinator accepts an action only for
// one of them, so the two never disagree. Twin of Rust
// `review::offered_action_drawers`.

import LocusKit

extension CommunityReviewEngine {

    /// The most actions one session offers.
    private static let actionCap = 20

    /// The active drawers (not tombstoned, not added by a `system:` origin),
    /// sorted by id ascending, first 20.
    static func offeredActionDrawers(_ drawers: [Drawer]) -> [Drawer] {
        Array(
            drawers
                .filter { $0.tombstonedAt == nil && !$0.addedBy.hasPrefix("system:") }
                .sorted { $0.id < $1.id }
                .prefix(actionCap)
        )
    }
}
