import GeniusLocusKit
import GeniusLocusKitSchemaMigrations

public struct CommunityEstateUpgradeRequired: Error, Sendable, Equatable, CustomStringConvertible {
    public let found: EstateFormatVersion?
    public let refusal: GLKMigrationCatalogError

    public init(found: EstateFormatVersion?, refusal: GLKMigrationCatalogError) {
        self.found = found
        self.refusal = refusal
    }

    public var description: String { refusal.description }
}
