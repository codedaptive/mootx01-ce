import Foundation

public struct HarnessMemoryHookDirectoryError: Error, Equatable, Sendable, LocalizedError {
    public let path: String

    public init(path: String) {
        self.path = path
    }

    public var errorDescription: String? { "a directory, not the hook script mootx01 placed" }
}
