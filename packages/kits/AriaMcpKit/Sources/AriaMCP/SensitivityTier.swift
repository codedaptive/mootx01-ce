// SensitivityTier.swift

import Foundation

/// One of the two lockable sensitivity tiers out-of-band sensitivity grants governs.
public enum SensitivityTier: String, Sendable, Equatable, CaseIterable {
    case restricted
    case secret
}
