// HarnessMemoryRecord.swift
//
// Harness Memory Mode: one estate memory record. Overview: HarnessMemoryPaths.swift.

import Foundation

/// A memory record retrieved from the estate.
public struct HarnessMemoryRecord: Sendable {
    public let id: String
    public let location: String
    public let content: String
    public let eventTime: Date
    public let isSuperseded: Bool

    public init(
        id: String,
        location: String,
        content: String,
        eventTime: Date,
        isSuperseded: Bool
    ) {
        self.id = id
        self.location = location
        self.content = content
        self.eventTime = eventTime
        self.isSuperseded = isSuperseded
    }
}
