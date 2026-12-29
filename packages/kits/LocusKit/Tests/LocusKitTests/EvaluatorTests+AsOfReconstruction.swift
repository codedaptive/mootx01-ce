import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Historical reconstruction (§ 7.9.6)

    @Test("asOf reconstructs the pre-withdraw bitmap via AuditLogFold over the audit log")
    func asOf_reconstructsWithdrawnState() async throws {
        let estate = try await makeEstate()
        let d = try await captureAndConfirm(frame(content: "ephemeral"), into: estate)
        // The user-confirm mutation's HLC is the asOf to reconstruct
        // the pre-withdraw state: capture is event[0], the confirm is
        // event[1], the withdraw will be event[2]. Folding up to the
        // confirm HLC yields state=active + confirmation=userConfirmed.
        let preWithdraw = try await estate.auditTrail(rowID: d.id)
        guard preWithdraw.count >= 2 else {
            Issue.record("expected at least the capture + confirm events")
            return
        }
        let asOfHLC = preWithdraw.last!.hlc
        try await estate.withdraw(rowID: d.id, reason: "test", now: TestInstant.now)

        let historical = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .userConfirmed],
                        asOf: asOfHLC),
            now: TestInstant.now
        )
        let historicalRows = await drain(historical)
        #expect(historicalRows.count == 1, "drawer should be visible at the capture HLC (state was active)")

        let current = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .userConfirmed]),
            now: TestInstant.now
        )
        let currentRows = await drain(current)
        #expect(currentRows.isEmpty, "drawer should be excluded after withdraw (state=withdrawn)")
    }
}
