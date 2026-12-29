extension EstateDatabaseState: CustomStringConvertible {
    /// The Rust `Display` twin for provision refusals; a new database never prints its token.
    public var description: String {
        switch self {
        case .new: "new"
        case .notAnEstate: "not an estate (tables but no PersistenceKit ledger)"
        case .migrationRequired: "estate format stamp missing; run mootx01 upgrade"
        case .stamped(let version): "stamped \(version)"
        }
    }
}
