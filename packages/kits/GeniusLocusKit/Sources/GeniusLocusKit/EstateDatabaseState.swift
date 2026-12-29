public enum EstateDatabaseState: Sendable, Equatable {
    case new(NewEstateDatabase)
    case notAnEstate
    case migrationRequired
    case stamped(EstateFormatVersion)
}
