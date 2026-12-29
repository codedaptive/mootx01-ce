#if GLK_MIGRATION_V1_18_TO_V1_19
import Foundation
import GeniusLocusKit
import PersistenceKit

/// Errors the 1.18→1.19 posture-declaration stamp hop raises.
public enum PostureDeclarationStampMigrationError: Swift.Error, Sendable, Equatable {
    /// The estate carries a stamp other than 1.18 or 1.19, or no stamp. The hop
    /// refuses before any write, so the estate is left unchanged.
    case unsupportedFormat(EstateFormatVersion?)
}
#endif
