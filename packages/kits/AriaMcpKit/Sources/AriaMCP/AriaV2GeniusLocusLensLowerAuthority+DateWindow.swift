// AriaV2GeniusLocusLensLowerAuthority+DateWindow.swift — the bounded lens time window.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    /// Three years in seconds, counting each year as 365.25 days.
    static let maximumWindowSeconds: TimeInterval = 3 * 365.25 * 24 * 60 * 60

    func dateWindow(
        _ request: AriaV2RecallLensRequest, start: String, end: String
    ) async throws -> ClosedRange<Date> {
        let lower = try iso8601Date(request, start)
        let upper = try iso8601Date(request, end)
        guard lower <= upper else {
            throw AriaV2LensLower.refusal("The lens time window must not be inverted.")
        }
        // The call's start_date / end_date window narrows
        // the lens's own window to their overlap; no overlap is a refusal, not
        // an empty scan.
        if let callWindow = try await AriaV2EventWindow.window() {
            guard let narrowed = callWindow.intersect(lower...upper) else {
                throw AriaV2LensLower.refusal(
                    "The start_date / end_date window does not overlap the lens time window.")
            }
            return try boundedWindow(narrowed)
        }
        return try boundedWindow(lower...upper)
    }

    private func boundedWindow(_ range: ClosedRange<Date>) throws -> ClosedRange<Date> {
        let lower = range.lowerBound
        let upper = range.upperBound
        // A window spanning decades scans the entire corpus and exhausts
        // memory, so the span is capped at three years — generous for any
        // analytical query.
        guard upper.timeIntervalSince(lower) <= Self.maximumWindowSeconds else {
            throw AriaV2LensLower.refusal(
                "The lens time window must not exceed three years; reduce the range.")
        }
        return lower...upper
    }
}
