import Foundation

public enum VersionCompatibilityVerdict: String, Sendable, Equatable, CaseIterable {
    case compatible
    case generationDowngrade
    case keepOwnerNoOverlap
    case candidateCannotReadEstate
    case legacyNotEligibleForAutomatedTakeover
    case updateApp
    case updateCliService
    case updateCliClient
    case repairOwnership
}
