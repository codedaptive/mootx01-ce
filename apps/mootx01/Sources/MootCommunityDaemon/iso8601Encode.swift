// iso8601Encode.swift
// The ISO8601 date encoder shared by the review and Obsidian types.

import Foundation

/// ISO8601 encoder shared by the review and Obsidian types.
///
/// Uses fractional-seconds format to match the contract's "date-time" type.
/// Stable output for the same Date input — does not depend on locale or TZ.
func iso8601Encode(_ date: Date) -> String {
    let fmt = ISO8601DateFormatter()
    fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return fmt.string(from: date)
}
