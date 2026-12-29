public enum MigrationRequiredCause: Sendable, Equatable, CustomStringConvertible {
    case unstamped
    case storageLayout(stored: Int, required: Int)
    case formatStamp(stored: EstateFormatVersion, required: EstateFormatVersion)
    case kitSchema(kit: String, stored: Int, required: Int)

    public var description: String {
        switch self {
        case let .formatStamp(stored, required):
            return "estate format \(stored) requires migration to \(required); run mootx01 upgrade with the estate stopped"
        case let .kitSchema(kit, stored, required):
            return "\(kit) schema \(stored) requires migration to \(required); run mootx01 upgrade with the estate stopped"
        case .unstamped:
            return "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"
        case let .storageLayout(stored, required):
            return "estate storage layout requires migration: persistence-kit-layout at \(stored), current \(required); run mootx01 upgrade with the estate stopped"
        }
    }
}
