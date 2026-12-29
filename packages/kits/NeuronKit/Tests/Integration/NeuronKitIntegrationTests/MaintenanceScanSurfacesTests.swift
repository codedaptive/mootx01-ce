import Foundation
import GeniusLocusKit
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import IntellectusLib
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

// RIT: real GLK lifecycle gates joined to NeuronKit's maintenance adapters
// and daemon (S-588 amended by S-593). Rust twin: maintenance_scan_surfaces.rs.
private let maintenanceScanNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Counts attempts and forwards every write to the production estate sink.
/// No fake write succeeds in place of GLK's actual proposal/diary/provenance verb.
private actor ObservedMaintenanceEstateSink: MaintenanceProposalSink {
    let base: EstateMaintenanceSink
    private(set) var calls = [0, 0, 0]

    init(kit: GeniusLocusKit, handle: EstateHandle) {
        base = EstateMaintenanceSink(handle: handle, kit: kit)
    }

    func propose(_ frame: ProposeFrame, now: Date) async throws {
        calls[0] += 1
        try await base.propose(frame, now: now)
    }

    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        calls[1] += 1
        try await base.recordCycleDiary(entry, now: now)
    }

    func updateEnrichmentStatus(rowID: RowID, newProvenance: Int64, now: Date) async throws {
        calls[2] += 1
        try await base.updateEnrichmentStatus(rowID: rowID, newProvenance: newProvenance, now: now)
    }
}

private actor ObservedMaintenanceHealthDuty: PerformanceHealthDuty {
    private(set) var calls = 0

    func runHealthDuty(watermarkMs: Int64, now: Date) async throws -> Int64 {
        calls += 1
        return watermarkMs
    }
}

// Other integration tests install sinks only under the Intellectus lock. Filter to health
// metrics so concurrent estate fixtures' ordinary capture telemetry is irrelevant.
private final class MaintenanceHealthMetrics: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var names: [String] = []

    func receive(_ sample: StatSample) {
        guard case .metric(let name, _, _, _) = sample,
              name.hasPrefix("neuronkit.perf_health.") else { return }
        lock.withLock { names.append(name) }
    }

    func takeNames() -> [String] {
        lock.withLock {
            let result = names
            names.removeAll()
            return result
        }
    }
}

@Suite("Maintenance scan errors across GLK and NeuronKit", .serialized)
struct MaintenanceScanSurfacesTests {
    private func estate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "maintenance-scan-rit")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: maintenanceScanNow)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: maintenanceScanNow)
        do {
            _ = try await kit.capture(handle, CaptureFrame(
                content: "A maintenance scan must not become an empty success after close.",
                channel: .typed, room: "maintenance-scan-rit", latticeAnchor: .udc("000"),
                addedBy: "integration", embeddingModelID: "no-embedding"
            ), now: maintenanceScanNow)
            let reader = EstateMaintenanceReader(handle: handle, kit: kit)
            #expect(try await reader.activeDrawers().count == 1)
            #expect(try await kit.recallProposals(handle).isEmpty)
            #expect(try await kit.readDiaryEntries(in: handle, agentName: "maintenance-daemon", now: maintenanceScanNow).isEmpty)
            return (kit, handle)
        } catch {
            try await kit.close(handle)
            throw error
        }
    }

    private func expectFailure(
        _ expected: GeniusLocusKitError,
        _ body: () async throws -> Void
    ) async throws {
        do {
            try await body()
            Issue.record("Expected the real estate's lifecycle error, not empty success")
        } catch let error as GeniusLocusKitError {
            #expect(error == expected)
        }
    }

    private func assertFailedCycle(
        kit: GeniusLocusKit, handle: EstateHandle, expected: GeniusLocusKitError
    ) async throws {
        let reader = EstateMaintenanceReader(handle: handle, kit: kit)
        let sink = ObservedMaintenanceEstateSink(kit: kit, handle: handle)
        let duty = ObservedMaintenanceHealthDuty()
        let daemon = MaintenanceDaemon(
            reader: reader, sink: sink, policyStore: InMemoryMaintenancePolicyStore(),
            performanceHealthDuty: duty
        )
        try await expectFailure(expected) { _ = try await reader.activeDrawers() }
        try await expectFailure(expected) { _ = try await daemon.triggerMaintenanceCycle(now: maintenanceScanNow) }
        try await expectFailure(expected) { _ = try await daemon.pump(now: maintenanceScanNow) }
        #expect(await sink.calls == [0, 0, 0])
        #expect(await duty.calls == 0)
        #expect(await daemon.due(now: maintenanceScanNow))
        // The fixture proved the stored proposal/maintenance diary sets empty
        // while open; zero forwarded write attempts preserve that outcome. The
        // closed storage is not reused to inspect it (GLK close owns its lifetime).
    }

    @Test("A closed estate's real reader error reaches the daemon before any write or health duty")
    func rit_closed_estate_scan_error_reaches_cycle_without_writes_or_health_duty() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await estate()
            try await kit.close(handle)
            try await assertFailedCycle(kit: kit, handle: handle, expected: .estateNotOpen(estateUUID: handle.estateUUID))
        }
    }

    @Test("A quiesced estate's real reader error reaches the daemon before any write or health duty")
    func rit_quiesced_estate_scan_error_reaches_cycle_without_writes_or_health_duty() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await estate()
            do {
                try await kit.quiesce(handle)
                try await assertFailedCycle(kit: kit, handle: handle, expected: .estateQuiesced(estateUUID: handle.estateUUID))
            } catch {
                try await kit.close(handle)
                throw error
            }
            try await kit.close(handle)
        }
    }

    @Test("An open estate is the positive control: the real sink stores a diary and the due duty runs")
    func rit_open_estate_cycle_writes_diary_and_runs_due_health_duty() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await estate()
            do {
                let sink = ObservedMaintenanceEstateSink(kit: kit, handle: handle)
                let duty = ObservedMaintenanceHealthDuty()
                let daemon = MaintenanceDaemon(
                    reader: EstateMaintenanceReader(handle: handle, kit: kit), sink: sink,
                    policyStore: InMemoryMaintenancePolicyStore(), performanceHealthDuty: duty
                )
                _ = try await daemon.triggerMaintenanceCycle(now: maintenanceScanNow)
                #expect(await duty.calls == 1)
                let calls = await sink.calls
                #expect(calls[1] == 1)
                let entries = try await kit.readDiaryEntries(in: handle, agentName: "maintenance-daemon", now: maintenanceScanNow)
                #expect(entries.count == 1)
                #expect(entries.first?.topic == "maintenance-cycle")
            } catch {
                try await kit.close(handle)
                throw error
            }
            try await kit.close(handle)
        }
    }

    @Test("The governor's production maintenance engine forwards the closed estate error")
    func rit_governor_maintenance_cycle_surfaces_closed_estate_scan_failure() async throws {
        await EstateFDCWarmup.completion.value
        try await withIntellectusLock {
            try #require(!Intellectus.isEnabled)
            let metrics = MaintenanceHealthMetrics()
            Intellectus.install(sink: metrics)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink())
            }

            // A real, live governor establishes that this observer sees its installed
            // health duty. A fresh governor below still has that duty due on failure.
            let (controlKit, controlHandle) = try await estate()
            do {
                let control = AutonomicGovernor(
                    kit: controlKit, handle: controlHandle, poolDirectory: nil,
                    poolTableArtifactURL: nil, clock: { maintenanceScanNow }
                )
                let controlMaintenance = await control.maintenance
                _ = try await controlMaintenance.triggerMaintenanceCycle(now: maintenanceScanNow, categories: .tombstone)
                #expect(metrics.takeNames().filter { $0 == "neuronkit.perf_health.ingest_sample_count" }.count == 1)
            } catch {
                try await controlKit.close(controlHandle)
                throw error
            }
            try await controlKit.close(controlHandle)
            _ = metrics.takeNames()

            let (kit, handle) = try await estate()
            let governor = AutonomicGovernor(
                kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil,
                clock: { maintenanceScanNow }
            )
            let maintenance = await governor.maintenance
            try await kit.close(handle)
            try await expectFailure(.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await maintenance.triggerMaintenanceCycle(now: maintenanceScanNow, categories: .tombstone)
            }
            #expect(await maintenance.due(now: maintenanceScanNow))
            // An attempted production health read on the closed handle would emit
            // duty_error. Neither that nor any successful-health metric may appear.
            #expect(metrics.takeNames().isEmpty)
        }
    }
}
