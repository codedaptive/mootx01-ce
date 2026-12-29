// ProposalTests+CompositeAndState.swift
// The composite operational round-trip and adjective state accessor tests
// of ProposalTests.

import Foundation
import Testing
@testable import LocusKit

extension ProposalTests {

    // MARK: - Composite operational round-trip (all five axes at once)

    /// kind=.mutateDrawer(1) | target=.tunnel(1)<<6 | confirm=.agent(1)<<12
    /// | genby=.manual(3)<<18 | confidence=.high(32)<<24. Each axis must
    /// decode independently with no bleed across the 6-bit boundaries.
    @Test("composite operational bitmap round-trips through all five §2.4 accessors")
    func compositeOperational() {
        let raw: Int64 =
            Int64(ProposalKind.mutateDrawer.rawValue)
            | (Int64(ProposalTargetObjectType.tunnel.rawValue) << 6)
            | (Int64(ProposalConfirmationSource.agent.rawValue) << 12)
            | (Int64(ProposalGeneratedByClass.manual.rawValue) << 18)
            | (Int64(ProposalConfidenceBucket.high.rawValue) << 24)
        let p = sampleProposal(operationalBitmap: raw)
        #expect(p.proposalKind == .mutateDrawer)
        #expect(p.targetObjectType == .tunnel)
        #expect(p.confirmationSource == .agent)
        #expect(p.generatedByClass == .manual)
        #expect(p.confidenceBucket == .high)
    }

    // MARK: - Adjective state accessor (cookbook §2.3 bits 0–5)

    @Test("state decodes the adjective lifecycle axis (bits 0–5)")
    func stateAccessor() {
        #expect(sampleProposal(adjectiveBitmap: 0).state == .active)
        #expect(sampleProposal(adjectiveBitmap: 1).state == .pending)
        #expect(sampleProposal(adjectiveBitmap: 3).state == .accepted)
        #expect(sampleProposal(adjectiveBitmap: 18).state == .withdrawn)
        #expect(sampleProposal(adjectiveBitmap: 32).state == .rejected)
        // Bits above the 0–5 window must not leak into the accessor.
        #expect(sampleProposal(adjectiveBitmap: (1 << 6) | (1 << 30)).state == .active)
    }
}
