import Foundation

public struct RestoreResult: Sendable {
    public let location: String
    public let filePath: String
    public let outcome: Outcome
    let listingError: String?

    init(location: String, filePath: String, outcome: Outcome, listingError: String? = nil) {
        self.location = location
        self.filePath = filePath
        self.outcome = outcome
        self.listingError = listingError
    }
}
