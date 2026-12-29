import Foundation

enum TestInstant {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
    static let clock: @Sendable () -> Date = { TestInstant.now }
}
