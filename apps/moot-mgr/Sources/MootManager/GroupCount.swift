// GroupCount.swift
//
// Sample counts for one group key, the per-dropbox and per-estate rows of a StatusReport.

import Foundation

// MARK: - GroupCount

/// Sample counts attributed to one group key (a dropbox id or an estate id).
public struct GroupCount: Sendable, Equatable {
    /// The group key — a dropbox id (for by-dropbox groups) or an estate id
    /// (for by-estate groups).
    public let key: String
    /// Number of metric samples attributed to this group.
    public let metricCount: Int
    /// Number of event samples attributed to this group.
    public let eventCount: Int

    public init(key: String, metricCount: Int, eventCount: Int) {
        self.key = key
        self.metricCount = metricCount
        self.eventCount = eventCount
    }
}
