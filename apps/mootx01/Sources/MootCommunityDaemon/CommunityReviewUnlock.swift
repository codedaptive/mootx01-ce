// CommunityReviewUnlock.swift
// The caller's unlock for one review call (LOCUSKIT_SPEC § B-8c).

import LocusKit

/// The caller's real unlock for one review call (LOCUSKIT_SPEC § B-8c): the
/// maximum tier it may read and whether it is
/// exportable-only. It comes from the verified dispatcher's recall policy,
/// never from the request arguments. The review lists only drawers it admits
/// and tombstones under it, so the view and the resolution agree.
public struct CommunityReviewUnlock: Sendable, Equatable {
    /// The highest tier the caller may read.
    public let maximumSensitivity: AdjectiveSensitivity
    /// True when the caller may see only drawers marked public.
    public let exportableOnly: Bool

    /// An unlock reading up to `maximumSensitivity`, restricted to drawers
    /// marked public when `exportableOnly`.
    public init(maximumSensitivity: AdjectiveSensitivity, exportableOnly: Bool) {
        self.maximumSensitivity = maximumSensitivity
        self.exportableOnly = exportableOnly
    }

    /// The sidecar scope of this unlock, for example `16` or
    /// `16-exportable`: review sessions are stored per scope so callers at
    /// different unlocks never share one.
    var sidecarScope: String {
        "\(maximumSensitivity.rawValue)\(exportableOnly ? "-exportable" : "")"
    }

    /// Whether the caller may read `drawer`: its tier, read up (an off-tier
    /// raw counts as the next tier above it), is within the unlock, and it is
    /// public when the caller is exportable-only.
    func admits(_ drawer: Drawer) -> Bool {
        drawer.adjectiveSensitivityReadUp.rawValue <= maximumSensitivity.rawValue
            && (!exportableOnly || drawer.exportability == .public_)
    }
}
