// MARK: - Errors

public enum VaultResidentError: Error, Equatable, CustomStringConvertible {
    case vaultNotFound(path: String)
    /// A poll interval below 1 second. `setting` is "vault poll interval" or
    /// "estate poll interval"; the Rust port spells the same text.
    case invalidPollInterval(setting: String, seconds: Int)

    public var description: String {
        switch self {
        case .vaultNotFound(let path):
            return "VaultResidentService: vault directory not found at '\(path)'"
        case .invalidPollInterval(let setting, let seconds):
            return "VaultResidentService: the \(setting) must be at least 1 second (got \(seconds))"
        }
    }
}
