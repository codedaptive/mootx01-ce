// SubjectBackfillWait.swift
//
// The subject-backfill lane's wait after its producer answers
// `SubjectProducerError.unavailable`: the service's moment, not a property of
// any drawer. Held in memory, one record per estate on the coordinator, and
// dropped in `close`; a restart that loses it costs one early try.

import Foundation

/// A recorded wait: the sweep does not ask the producer before `until`, and
/// the lane reports `reason` until a sweep past the wait is not answered
/// `.unavailable`.
struct SubjectBackfillWait: Sendable, Equatable {
    /// How long the lane waits after an `.unavailable` answer: 300 s, the same
    /// wait fact extraction gives a provider-unavailable source
    /// (`FactExtractionError.unavailable` in FactExtractionBatchWork+runSources.swift).
    static let duration: TimeInterval = 300

    let until: Date
    let reason: String

    /// The wait that starts at `now` for an `.unavailable(reason)` answer.
    init(reason: String, from now: Date) {
        self.until = now.addingTimeInterval(Self.duration)
        self.reason = reason
    }

    /// True while `now` is before `until`.
    func holds(at now: Date) -> Bool { now < until }

    /// The suffix the subject_backfill lane detail carries while this wait is
    /// recorded (the fact-extraction lane's blocked-reason form).
    var laneDetailSuffix: String { "; blocked reason: \(reason)" }
}
