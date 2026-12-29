// MountSkipReason.swift
import Foundation

/// Why a mount was skipped rather than served (R-301).
enum MountSkipReason: Equatable, Sendable {
    /// The mount names the default estate, which the default host already serves.
    case defaultEstate
    /// The mount names an estate an earlier admitted mount already serves.
    case repeatsMount
}
