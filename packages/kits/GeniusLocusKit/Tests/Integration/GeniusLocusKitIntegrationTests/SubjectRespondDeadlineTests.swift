// SubjectRespondDeadlineTests.swift
//
// Proves the default deadline schedule fires its callback on the deadline queue, through a real Dispatch timer.

import Testing
import Foundation
@testable import GeniusLocusKit

@Test func defaultScheduleFiresOnTheDeadlineQueue() async {
    let key = DispatchSpecificKey<Int>()
    SubjectRespondDeadline.deadlineQueue.setSpecific(key: key, value: 1)
    defer { SubjectRespondDeadline.deadlineQueue.setSpecific(key: key, value: nil) }
    let onDeadlineQueue: Bool = await withCheckedContinuation { continuation in
        SubjectRespondDeadline.dispatchSchedule(.zero) {
            continuation.resume(returning: DispatchQueue.getSpecific(key: key) == 1)
        }
    }
    #expect(onDeadlineQueue)
}
