import Foundation
import Testing
@testable import NeuronKit

@Suite("Governor signature refusal")
struct GovernorSignatureRefusalTests {
    @Test(arguments: SignatureDuty.allCases)
    func signatureGatedDutyRefusedReadStampsNothing(_ duty: SignatureDuty) async throws {
        try await withSharedIntellectusLock {
            let now = Date(timeIntervalSince1970: 5_000_000)
            let refusedState = SignatureRefusalState()
            let refusedGovernor = signatureRefusalGovernor(refusedState)
            let refused = await refusedGovernor.tick(now: now)
            await refusedGovernor.stop()
            #expect(!signatureDutyFired(refused, duty))
            #expect(await refusedState.count(duty) == 0)

            let state = SignatureRefusalState()
            let governor = signatureRefusalGovernor(state)
            let first = await governor.tick(now: now)
            #expect(!signatureDutyFired(first, duty))
            let readsBeforeRetry = await state.reads
            #expect(readsBeforeRetry > 0)
            await state.answer()
            let second = await governor.tick(now: now)
            #expect(signatureDutyFired(second, duty))
            #expect(await waitUntil { await state.count(duty) > 0 })
            await governor.stop()
            #expect(await state.reads > readsBeforeRetry)
            #expect(await state.count(duty) == 1)
        }
    }

    @Test
    func signatureGatedAnalyticsRefusedWithoutHandler() async throws {
        try await withSharedIntellectusLock {
            let state = SignatureRefusalState()
            let governor = signatureRefusalGovernor(state, analytics: false)
            let report = await governor.tick(now: Date(timeIntervalSince1970: 5_000_000))
            await governor.stop()
            #expect(!report.graphAnalyticsFired)
        }
    }

    @Test
    func signatureGatedTopologyWithoutDutyFollowsCadence() async throws {
        try await withSharedIntellectusLock {
            let governor = signatureRefusalGovernor(SignatureRefusalState(), topology: false)
            let now = Date(timeIntervalSince1970: 5_000_000)
            let first = await governor.tick(now: now)
            let second = await governor.tick(now: now)
            await governor.stop()
            #expect(first.topologySnapshotFired)
            #expect(!second.topologySnapshotFired)
        }
    }
}
