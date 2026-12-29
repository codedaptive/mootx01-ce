// DrainDutyPassInstantTests.swift
//
// DrainCommand.settle pays a fact-extraction retry due after drain starts.
// One test waits out the scheduled retry in real time (about 30 s), pinning
// each duty pass to its start instant rather than drain's earlier `now`.
// The other schedules a retry in the future and injects a clock past its due
// time, pinning the no-sleep retry path. Both use a real SQLite estate and
// RetryFactExtractor, set up by DrainDutyPassFixture.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Drain duty pass clock", .catalogScope, .quietOutput)
struct DrainDutyPassInstantTests {
    @Test func drainPaysOwedRootRebuild() async throws {
        let (record, selector) = try await DrainDutyPassFixture.makeRootRebuildOwed(
            selector: "estates/drain-root-rebuild-paid")
        let stderr = CapturedText()
        let settled = CapturedText()
        try await DrainDutyPassFixture.withSubjectRiderOff {
            try await Mootx01Output.$writer.withValue(.init(
                standardOutput: { _ in }, standardError: { stderr.append($0) })) {
                try await DrainCommand.drain(db: selector, settled: { _ in settled.append("called") })
            }
        }
        let lines = stderr.value.split(separator: "\n")
        #expect(lines.contains("mootx01 drain: root-rebuild — 1 paid, 0 remaining"))
        #expect(lines.contains { $0.contains("duties settled") })
        #expect(!stderr.value.contains("roots still owed"))
        #expect(settled.value == "called")
        #expect(DrainCommand.walSidecars(in: record.directory).isEmpty)
    }

    @Test func drainRefusesWhenRootRebuildRemainsOwed() async throws {
        let (record, selector) = try await DrainDutyPassFixture.makeRootRebuildOwed(
            selector: "estates/drain-root-rebuild-blocked")
        let stderr = CapturedText()
        let settled = CapturedText()
        try await DrainDutyPassFixture.withSubjectRiderOff {
            await Mootx01Output.$writer.withValue(.init(
                standardOutput: { _ in }, standardError: { stderr.append($0) })) {
                do {
                    try await DrainCommand.drain(
                        db: selector, settled: { _ in settled.append("called") },
                        opened: { $0.foregroundGate.enter() })
                    Issue.record("drain must fail while roots are still owed")
                } catch let code as ExitCode {
                    #expect(code == .failure)
                } catch {
                    Issue.record("expected ExitCode.failure, got \(error)")
                }
            }
        }
        let lines = stderr.value.split(separator: "\n")
        #expect(lines.contains(Substring("mootx01 drain: roots still owed for \(record.name)")))
        #expect(!stderr.value.contains("duties settled"))
        #expect(settled.value.isEmpty)
        #expect(DrainCommand.walSidecars(in: record.directory).isEmpty)
    }

    @Test func settlePaysRetryDueAfterDrainStart() async throws {
        let fixture = try await DrainDutyPassFixture.make(selector: "estates/drain-duty-clock")
        let (kit, handle, source) = (fixture.kit, fixture.handle, fixture.source)

        // Passes at one instant schedule the captured source's malformed-answer
        // retry without sleeping it out; the estate's other sources complete
        // empty. A batch limit may leave the source out of the first pass, so
        // up to five passes run until something retries or nothing is runnable.
        let retryInstant = Date()
        var before = try await kit.factExtractionWorkStatus(handle, now: retryInstant)
        for _ in 0..<5 where before.retrying == 0 && before.runnable > 0 {
            _ = try await kit.runFactExtractionBatch(handle, now: retryInstant)
            before = try await kit.factExtractionWorkStatus(handle, now: retryInstant)
        }
        let drainStart = retryInstant.addingTimeInterval(-3600)
        let retryAt = try #require(before.nextRetryAt)
        #expect(before.retrying == 1)
        #expect(retryAt.timeIntervalSince(drainStart) > 120)
        #expect(try await !kit.recallKGFacts(handle).contains { $0.sourceDrawerID == source.id },
            "the captured source's fact is owed before drain runs")

        try await DrainDutyPassFixture.withSubjectRiderOff {
            try await DrainCommand.settle(kit: kit, handle: handle, storage: fixture.storage,
                newDatabase: nil, estate: fixture.record,
                encryption: .plaintext, declaration: nil, now: drainStart)
        }
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.contains { $0.sourceDrawerID == source.id && $0.evidenceQuote == RetryFactExtractor.fact.evidenceQuote })
        try await kit.close(handle)
    }

    @Test func settlePaysFutureRetryUsingInjectedClockWithoutSleeping() async throws {
        let fixture = try await DrainDutyPassFixture.make(selector: "estates/drain-duty-clock-future")
        let (kit, handle, source) = (fixture.kit, fixture.handle, fixture.source)

        // Schedule the malformed response's retry far enough ahead that a
        // real-clock settle exits owed instead of sleeping until it is due.
        let retryInstant = Date().addingTimeInterval(600)
        var before = try await kit.factExtractionWorkStatus(handle, now: retryInstant)
        for _ in 0..<5 where before.retrying == 0 && before.runnable > 0 {
            _ = try await kit.runFactExtractionBatch(handle, now: retryInstant)
            before = try await kit.factExtractionWorkStatus(handle, now: retryInstant)
        }
        let retryAt = try #require(before.nextRetryAt)
        // drainStart keeps drain's start instant inside the retry window so the
        // injected clock, not drain's `now`, decides when the retry is due. With
        // the real clock the wait would be about 630 s (the +600 s schedule plus
        // the 30 s malformed-answer retry), above GLK's 120 s fact-retry cap, so
        // the settle would exit owed.
        let drainStart = retryAt.addingTimeInterval(-200)
        #expect(before.retrying == 1)
        #expect(retryAt.timeIntervalSinceNow > 120)
        #expect(try await !kit.recallKGFacts(handle).contains { $0.sourceDrawerID == source.id },
            "the captured source's fact is owed before drain runs")

        try await DrainDutyPassFixture.withSubjectRiderOff {
            try await DrainCommand.settle(kit: kit, handle: handle, storage: fixture.storage,
                newDatabase: nil, estate: fixture.record,
                encryption: .plaintext, declaration: nil, now: drainStart,
                clock: { retryAt.addingTimeInterval(1) })
        }
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.contains { $0.sourceDrawerID == source.id && $0.evidenceQuote == RetryFactExtractor.fact.evidenceQuote })
        try await kit.close(handle)
    }
}
#endif
