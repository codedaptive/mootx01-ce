public enum EstateFormatError: Error, Sendable, Equatable, CustomStringConvertible {
    case migrationRequired(current: EstateFormatVersion, cause: MigrationRequiredCause)
    case unsupported(found: EstateFormatVersion, current: EstateFormatVersion)
    case belowCompiledFloor(found: EstateFormatVersion, floor: EstateFormatVersion)
    case storage(reason: String)

    public var description: String {
        switch self {
        case let .migrationRequired(_, cause):
            return cause.description
        case let .unsupported(found, current):
            return "estate format \(found) is not directly supported by GLK \(current)"
        case let .belowCompiledFloor(found, floor):
            return "estate format \(found) is below this build's compiled migration floor \(floor)"
        case let .storage(reason):
            return "estate format storage failure: \(reason)"
        }
    }
}
