// StatusCounts.swift — LocusKit
//
// The counts an estate status reports, taken by SQL COUNT through the row
// store instead of by loading rows. Loading every drawer to count them would
// cost O(estate) per call.

import Foundation

/// The drawer counts of an estate status, each a COUNT query.
///
/// Every count covers the *visible* drawers: not tombstoned
/// (`tombstonedAt IS NULL`) and bulk-exportable (sensitivity bits 6–11 of
/// `adjectiveBitmap` are normal, raw 0, or elevated, raw 16). An undefined raw
/// reads as secret, as `Drawer.adjectiveSensitivity` reads it, so it is not visible.
public struct DrawerStatusCounts: Sendable, Equatable {
    /// Visible drawers whose RowState (bits 0–5) is a defined Cluster-A
    /// state: active, pending, contested or accepted (raw 0–3).
    public let active: Int
    /// Visible drawers with non-empty content: the drawers a subject is
    /// owed for.
    public let subjectEligible: Int
    /// `subjectEligible` drawers that carry a subject.
    public let subjectBearing: Int

    /// The three counts.
    public init(active: Int, subjectEligible: Int, subjectBearing: Int) {
        self.active = active
        self.subjectEligible = subjectEligible
        self.subjectBearing = subjectBearing
    }
}
