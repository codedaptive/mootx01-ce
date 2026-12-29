// AriaResident+EnqueueSignalDuty.swift
import Foundation
import GeniusLocusKit

extension AriaResident {
    /// The body of an enqueue-only signal closure: enqueues `kind` and answers
    /// 0 units, because the duty worker pays the batch off the tick, not the
    /// signal. A closed estate (`estateNotOpen` for a stale handle) also answers
    /// 0 without throwing, so the signal reports no work and records no error.
    /// Every other error is rethrown.
    static func enqueueSignalDuty(
        _ kind: DutyKind,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws -> Int {
        do {
            _ = try await kit.enqueueDuty(kind, in: handle, now: now)
        } catch GeniusLocusKitError.estateNotOpen {}
        return 0
    }
}
