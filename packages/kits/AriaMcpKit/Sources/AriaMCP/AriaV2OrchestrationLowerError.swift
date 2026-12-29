// AriaV2OrchestrationLowerError.swift — the typed lower-adapter failures.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Stable, typed lower-adapter failures.  Callers can distinguish a branch
/// disqualified by C-13 from a branch that reached another terminal state.
public enum AriaV2OrchestrationLowerError: Error, Sendable, Equatable {
    case selectedEstateMismatch
    case noAuthorizedFederationSource
    case multipleAuthorizedFederationSources
    case invalidLowerIdentity(String)
    case unsupportedFilter(String)
    case unsupportedOrdering(String)
    case unsupportedHydration(String)
    case unsupportedSensitivity(String)
    case unknownMigrationBranch(UUID)
    case disqualifiedMigrationBranch(UUID)
    case terminalMigrationBranch(UUID, status: String)
    /// CognitionKit refused a listed discard id, in a discard-only confirmation
    /// or in one that names a winner. `action` is its text; it names that
    /// caller-supplied id, and the status the branch holds where it has one
    /// (an unknown id has none).
    case migrationConfirmationRefused(action: String)

    public var code: String {
        switch self {
        case .selectedEstateMismatch: return "selected_estate_mismatch"
        case .noAuthorizedFederationSource: return "no_authorized_federation_source"
        case .multipleAuthorizedFederationSources: return "multiple_authorized_federation_sources"
        case .invalidLowerIdentity: return "invalid_lower_identity"
        case .unsupportedFilter: return "unsupported_filter"
        case .unsupportedOrdering: return "unsupported_ordering"
        case .unsupportedHydration: return "unsupported_hydration"
        case .unsupportedSensitivity: return "unsupported_sensitivity"
        case .unknownMigrationBranch: return "unknown_branch"
        case .disqualifiedMigrationBranch: return "disqualified_branch"
        case .terminalMigrationBranch: return "terminal_branch"
        case .migrationConfirmationRefused: return "confirmation_refused"
        }
    }
}
