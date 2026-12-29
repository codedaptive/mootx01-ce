import GeniusLocusKit

/// What `GLKMigrationCatalog.admitStamp` admits an estate's format stamp as:
/// already current, or historical and served by the compiled chain from `found`.
public enum StampAdmission: Sendable, Equatable {
    case current
    case historical(found: EstateFormatVersion)
}
