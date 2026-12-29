import Foundation

extension RestoreResult {
    public enum Outcome: Sendable, Equatable {
        case restored
        case skipped(String)
        case failed(String)
    }
}
