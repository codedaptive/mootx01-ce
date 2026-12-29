import Foundation

/// The fixed instant the review tests generate sessions at and stamp their
/// drawer mutations at; they seed drawers before it.
public let testNow: Date = {
    let fmt = ISO8601DateFormatter()
    fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return fmt.date(from: "2026-08-23T09:00:00.000Z")!
}()
