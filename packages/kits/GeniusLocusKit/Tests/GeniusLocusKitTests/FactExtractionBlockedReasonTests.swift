import Testing
@testable import GeniusLocusKit

/// A blocked source's reason (a model that loaded on no unit, say) is in
/// the detail; without one the detail is unchanged.
/// Rust twin: `the_blocked_reason_is_in_the_detail`.
@Test("a blocked source's reason is in the fact extraction status detail")
func blockedReasonIsInTheDetail() {
    var status = FactExtractionWorkStatus()
    status.blocked = 1
    let plain = status.detail
    #expect(plain.hasSuffix("blocked: 1, rejected: 0, not applicable: 0, empty: 0"))
    status.blockedReason = "finder member: unavailableBackend"
    #expect(status.detail == plain + "; blocked reason: finder member: unavailableBackend")
}
