// CommunityReviewUnlock+HiddenCount.swift
//
// The number of review records a caller's unlock hides (LOCUSKIT_SPEC § B-8c,
// R-363): reported as the review session's skippedCount, so the Review Center
// can say how many it does not show without naming them.

import LocusKit

extension CommunityReviewUnlock {
    /// The number of `drawers` a review session would list but this unlock
    /// does not admit. Only active drawers count: the review engine's own
    /// filter drops tombstoned drawers and system-origin drawers (`addedBy`
    /// prefixed `system:`), so those are never review records and never
    /// hidden ones.
    func hiddenCount(in drawers: [Drawer]) -> Int {
        drawers.filter { $0.tombstonedAt == nil && !$0.addedBy.hasPrefix("system:") && !admits($0) }.count
    }
}
