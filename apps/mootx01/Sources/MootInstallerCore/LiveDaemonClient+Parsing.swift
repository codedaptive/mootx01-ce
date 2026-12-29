// LiveDaemonClient+Parsing.swift
//
// Harness Memory Mode: v2 envelope and date parsing. Overview: HarnessMemoryPaths.swift.

import Foundation

extension LiveDaemonClient {

    // MARK: - v2 envelope parsing

    /// Unwrap `result.structuredContent.data` from a v2 tool result.
    func dataObject(from result: Any) -> [String: Any]? {
        guard let obj = result as? [String: Any],
              let structured = obj["structuredContent"] as? [String: Any],
              let data = structured["data"] as? [String: Any] else {
            return nil
        }
        return data
    }

    /// Parse one element of `moot_memory_get`'s `data.memories` into a record.
    /// `placement.room` is the original location string; `state` is "active"
    /// or "superseded" (absent defaults to active). Returns nil when any
    /// required field is missing.
    func parseMemoryRecord(_ item: [String: Any]) -> HarnessMemoryRecord? {
        guard let memoryId = item["memory_id"] as? String,
              let placement = item["placement"] as? [String: Any],
              let location = placement["room"] as? String,
              let content = item["content"] as? String,
              let timeStr = item["event_time"] as? String,
              let eventTime = parseISO8601(timeStr) else {
            return nil
        }
        let isSuperseded = (item["state"] as? String) == "superseded"
        return HarnessMemoryRecord(
            id: memoryId, location: location, content: content,
            eventTime: eventTime, isSuperseded: isSuperseded
        )
    }

    // MARK: - Date helpers

    func formatISO8601(_ date: Date) -> String {
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime]
        return fmt.string(from: date)
    }

    private func parseISO8601(_ string: String) -> Date? {
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = fmt.date(from: string) { return d }
        fmt.formatOptions = [.withInternetDateTime]
        return fmt.date(from: string)
    }
}
