// EventKitSample.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

// MARK: - EventKit

public struct EventKitSample: Sendable {
    public let eventIdentifier: String
    public let title: String
    public let startDate: TimeInterval
    public let endDate: TimeInterval
    public let calendarIdentifier: String
    public let attendees: [String]
    public let location: String

    public init(eventIdentifier: String, title: String,
                startDate: TimeInterval, endDate: TimeInterval,
                calendarIdentifier: String, attendees: [String],
                location: String) {
        self.eventIdentifier = eventIdentifier
        self.title = title
        self.startDate = startDate
        self.endDate = endDate
        self.calendarIdentifier = calendarIdentifier
        self.attendees = attendees
        self.location = location
    }
}
