// WindowContains.swift
//
// Membership test of an event time in a `QueryDateWindow` (QueryDateWindow.swift).

import Foundation

/// True when an ISO event-time string falls inside the window (inclusive).
/// String comparison is correct because all values share the fixed-width
/// "YYYY-MM-DDTHH:MM:SSZ" shape (ISO8601 UTC sorts lexicographically).
public func windowContains(_ window: QueryDateWindow, eventTime: String) -> Bool {
    eventTime >= window.start && eventTime <= window.end
}
