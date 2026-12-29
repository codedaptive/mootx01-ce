// ConflictClaimStatus.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Signature

/// Claim standing at projection time.
public enum ConflictClaimStatus: String, Equatable, Sendable {
    case asserted, proposed, withdrawn, rejected
}
