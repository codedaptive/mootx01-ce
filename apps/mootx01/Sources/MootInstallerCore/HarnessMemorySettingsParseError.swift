import Foundation

public struct HarnessMemorySettingsParseError: Error, Equatable, Sendable, LocalizedError {
    public let detail: String

    public init(detail: String) {
        self.detail = detail
    }

    public var errorDescription: String? { detail }
}
