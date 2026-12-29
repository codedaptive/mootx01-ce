// EstateMaintenanceSinkTests.swift
//
// Unit tests for `EstateMaintenanceSink` built through its internal init over
// recording closures, so no estate is opened. The type is named
// `EstateMaintenanceSinkUnitTests` to stay distinct from the integration
// target's `EstateMaintenanceSinkTests`.

import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

/// Records what each estate write closure receives, with the `Date` it was handed.
private actor MaintenanceAdapterWrites {
    private(set) var proposeCalls: [(frame: ProposeFrame, now: Date)] = []
    private(set) var systemStateInstants: [Date] = []
    private(set) var diaryCalls: [(entry: DiaryEntry, now: Date)] = []

    nonisolated func makeSink() -> EstateMaintenanceSink {
        EstateMaintenanceSink(
            propose: { frame, now in await self.recordPropose(frame, now) },
            proposeSystemState: { _, now in await self.recordSystemState(now) },
            addDiaryEntry: { entry, now in await self.recordDiary(entry, now) },
            updateEnrichmentStatus: { _, _, _, _ in })
    }

    private func recordPropose(_ frame: ProposeFrame, _ now: Date) { proposeCalls.append((frame, now)) }
    private func recordSystemState(_ now: Date) { systemStateInstants.append(now) }
    private func recordDiary(_ entry: DiaryEntry, _ now: Date) { diaryCalls.append((entry, now)) }
}

/// Proves the sink hands the caller's `now` to the drawer proposal and the diary write.
@Suite("EstateMaintenanceSinkUnitTests")
struct EstateMaintenanceSinkUnitTests {

    /// `recordCycleDiary(_:now:)` passes the caller's `now`, not the entry's
    /// `filedAt`, to `addDiaryEntry`, and passes the entry itself unchanged.
    @Test func recordCycleDiaryHandsCallerNowToAddDiaryEntry() async throws {
        let writes = MaintenanceAdapterWrites()
        // filedAt differs from the caller's now so forwarding filedAt fails.
        let entry = DiaryEntry(
            agentName: "maintenance-daemon",
            entry: "maintenance cycle 1",
            topic: "maintenance-cycle",
            wing: "wing_maintenance-daemon",
            room: "diary",
            filedAt: Date(timeIntervalSince1970: 900_000),
            embeddingModelID: "")
        try await writes.makeSink().recordCycleDiary(entry, now: Date(timeIntervalSince1970: 1_700_000_123))
        let calls = await writes.diaryCalls
        #expect(calls.map(\.now) == [Date(timeIntervalSince1970: 1_700_000_123)])
        // The entry arrives as given, its filedAt not rewritten to now.
        #expect(calls.map(\.entry) == [entry])
    }

    /// `propose(_:now:)` sends a drawer-targeted frame to the `propose` write
    /// with the caller's `now`, and nothing to `proposeSystemState`.
    @Test func proposeDrawerFrameHandsCallerNowToPropose() async throws {
        let writes = MaintenanceAdapterWrites()
        // .disciplineViolation is not a system-state kind (isMaintenanceSystemState).
        let frame = ProposeFrame(target: "drawer-a", kind: .disciplineViolation, justification: "I-3")
        try await writes.makeSink().propose(frame, now: Date(timeIntervalSince1970: 1_700_000_123))
        let calls = await writes.proposeCalls
        #expect(calls.map(\.now) == [Date(timeIntervalSince1970: 1_700_000_123)])
        #expect(calls.map(\.frame) == [ProposeFrame(target: "drawer-a", kind: .disciplineViolation, justification: "I-3")])
        #expect(await writes.systemStateInstants.isEmpty)
    }
}
