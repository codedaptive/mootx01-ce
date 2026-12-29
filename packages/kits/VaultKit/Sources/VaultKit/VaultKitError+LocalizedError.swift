import Foundation

extension VaultKitError: LocalizedError {
    /// Returns `description`, so `localizedDescription` gives the same text.
    public var errorDescription: String? { description }
}
