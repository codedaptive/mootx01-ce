import Foundation

/// Artifact classes that must be purged before normal admission resumes.
public enum PurgeArtifactCategory: String, Sendable, Codable, Hashable, CaseIterable {
    case plaintext
    case localCache
    case searchIndex
    case embedding
    case spotlightDonation
    case notification
    case widget
    case archive
    case preview
    case derivedProjection
}
