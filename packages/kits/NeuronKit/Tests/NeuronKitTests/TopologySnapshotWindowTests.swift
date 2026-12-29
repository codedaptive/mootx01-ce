import Foundation
import GeniusLocusKit
import Testing
@testable import NeuronKit

@Suite struct TopologySnapshotWindowTests {
    @Test("topology reads respect the change signature and six-hour window", arguments: [
        (name: "unchanged", moved: false, elapsed: Optional<TimeInterval>(3_600), loads: 0),
        (name: "moved inside window", moved: true, elapsed: Optional<TimeInterval>(3_600), loads: 0),
        (name: "moved after window", moved: true, elapsed: Optional<TimeInterval>(21_601), loads: 1),
        (name: "first run after restart", moved: true, elapsed: Optional<TimeInterval>.none, loads: 1)
    ])
    func topologySnapshotDutyWindow(
        scenario: (name: String, moved: Bool, elapsed: TimeInterval?, loads: Int)
    ) async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            let calls = GrowthCallCount()
            let now = Date(timeIntervalSince1970: 1_750_000_000)
            await fake.addDrawer(id: "initial")
            let previous = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: now.addingTimeInterval(-25_000)
            ) { _, _, _, _ in }
            if scenario.moved {
                await fake.addDrawer(id: "added")
            }
            let drawersBefore = await fake.drawerLoadCount
            let tunnelsBefore = await fake.tunnelLoadCount
            let factsBefore = await fake.factLoadCount
            let treesBefore = await fake.treeLoadCount
            let writesBefore = await fake.metadataWriteCount

            let outcome = try await AutonomicGovernor.topologySnapshotDutyImpl(
                substrate: fake.substrate,
                now: now,
                previousFingerprint: previous.fingerprint,
                lastInputsReadAt: scenario.elapsed.map { now.addingTimeInterval(-$0) },
                inputsReadWindowMs: 21_600_000
            ) { _, _, _, _ in await calls.bump() }

            #expect(await fake.drawerLoadCount - drawersBefore == scenario.loads)
            #expect(await fake.tunnelLoadCount - tunnelsBefore == scenario.loads)
            #expect(await fake.factLoadCount - factsBefore == scenario.loads)
            #expect(await fake.treeLoadCount - treesBefore == scenario.loads)
            #expect(await calls.count == scenario.loads)
            #expect(outcome.inputsReadAt == (scenario.loads == 0 ? nil : now))
            if scenario.loads == 0 {
                #expect(await fake.metadataWriteCount == writesBefore)
                #expect(outcome.token.fingerprint == previous.fingerprint)
            }
        }
    }

    @Test func topologySnapshotDutyThrowingSignatureLoadsNothing() async throws {
        let fake = FakeGovernorGraphSubstrate()
        let calls = GrowthCallCount()
        await fake.addDrawer(id: "initial")
        await fake.failSignatureReads(with: GeniusLocusKitError.estateQuiesced(estateUUID: fake.estateUUID))

        await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: fake.estateUUID)) {
            try await AutonomicGovernor.topologySnapshotDutyImpl(
                substrate: fake.substrate,
                now: Date(timeIntervalSince1970: 1_750_000_000),
                previousFingerprint: "previous"
            ) { _, _, _, _ in await calls.bump() }
        }

        #expect(await fake.drawerLoadCount == 0)
        #expect(await fake.tunnelLoadCount == 0)
        #expect(await fake.factLoadCount == 0)
        #expect(await fake.treeLoadCount == 0)
        #expect(await fake.metadataWriteCount == 0)
        #expect(await calls.count == 0)
    }
}
