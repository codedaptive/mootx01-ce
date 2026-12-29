import Foundation
import Testing
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
@testable import GeniusLocusKit

@Test(arguments: [
    (name: "exhausted", lastLogical: Int32.max, titles: ["refused"],
     applied: [String](), drainedState: Optional<SignalState>.none),
    (name: "one stamp left", lastLogical: Int32.max - 1, titles: ["stamped", "refused"],
     applied: ["stamped"], drainedState: Optional<SignalState>.some(.lastRan))
])
func tickRefusesExhaustedHLCWithoutApplyingEmission(
    _ row: (name: String, lastLogical: Int32, titles: [String], applied: [String], drainedState: SignalState?)
) async throws {
    let (kit, handle) = try await openEstate(owner: "scheduler-hlc-refusal-\(row.name)")
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: handle.estateUUID, backend: .inMemory))
    try await PersistenceKitBackend.openSchema(on: storage)
    let scheduler = StandingSignalScheduler(
        handle: handle,
        hlcGenerator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: row.lastLogical),
        dispatcher: SchedulerDispatcher(kit: kit),
        queue: QueueKit(backend: PersistenceKitBackend(storage: storage)))
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let id = await scheduler.register(SignalSpec(
        name: "exhausted-hlc", trigger: .interval(seconds: 1),
        emit: { context in row.titles.map { title in
            .diagnostic(DiagnosticReport(title: title, detail: "test", observedAt: context.now))
        } }), registeredAt: now)
    let before = try #require(await scheduler.report().first { $0.signalID == id })
    #expect(before.state == .idle)

    do {
        try await scheduler.tick(now: now.addingTimeInterval(2))
        Issue.record("expected counterExhausted")
    } catch GeniusLocusKitError.counterExhausted {
    }

    let report = try #require(await scheduler.report().first { $0.signalID == id })
    #expect(report.recentDiagnostics.map(\.title) == row.applied)
    #expect(await scheduler.drainHistory().count == row.applied.count)
    #expect(report.lastRunAt == before.lastRunAt)
    #expect(report.state == (row.drainedState ?? before.state))
}
