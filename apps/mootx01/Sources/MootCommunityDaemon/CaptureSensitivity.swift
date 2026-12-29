// CaptureSensitivity.swift
// Capture sensitivity tier (CORE-04), byte-shape-exact from Contracts/community-1.1/contract.json.

import LocusKit

// CaptureSensitivity maps onto LocusKit's AdjectiveSensitivity:
//   "normal"     → AdjectiveSensitivity.normal     (raw 0)
//   "elevated"   → AdjectiveSensitivity.elevated   (raw 16)
//   "restricted" → AdjectiveSensitivity.restricted (raw 32)
//   "secret"     → AdjectiveSensitivity.secret     (raw 48)

/// Sensitivity tier for a captured record — contract enum.
///
/// Wire values (string) map one-to-one onto LocusKit's `AdjectiveSensitivity`.
/// Unknown wire values fail closed at parse time (see `CaptureArguments`).
public enum CaptureSensitivity: String, Sendable, Codable, CaseIterable {
    case normal       = "normal"
    case elevated     = "elevated"
    case restricted   = "restricted"
    case secret       = "secret"

    /// Map to the LocusKit adjective sensitivity for storage in the drawer bitmap.
    var adjectiveSensitivity: AdjectiveSensitivity {
        switch self {
        case .normal:       return .normal
        case .elevated:     return .elevated
        case .restricted:   return .restricted
        case .secret:       return .secret
        }
    }

    /// Initialise from a LocusKit adjective sensitivity. The switch is exhaustive
    /// over the four mapped cases.
    init?(_ adjective: AdjectiveSensitivity) {
        switch adjective {
        case .normal:       self = .normal
        case .elevated:     self = .elevated
        case .restricted:   self = .restricted
        case .secret:       self = .secret
        }
    }
}
