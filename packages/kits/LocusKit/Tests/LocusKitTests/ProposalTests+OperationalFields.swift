// ProposalTests+OperationalFields.swift
// The cookbook §2.4 operational bitmap field tests of ProposalTests: each
// axis's raw values and bit position.

import Foundation
import Testing
@testable import LocusKit

extension ProposalTests {

    // MARK: - §2.4 ProposalKind (bits 0–5)

    @Test("ProposalKind raw values match cookbook §2.4")
    func proposalKindRawValues() {
        #expect(ProposalKind.newTunnel.rawValue == 0)
        #expect(ProposalKind.mutateDrawer.rawValue == 1)
        #expect(ProposalKind.withdrawDrawer.rawValue == 2)
        #expect(ProposalKind.newKGFact.rawValue == 3)
        #expect(ProposalKind.associationPromotion.rawValue == 4)
        #expect(ProposalKind.miningPatternAdjustment.rawValue == 5)
        #expect(ProposalKind.actionProposal.rawValue == 6)
        #expect(ProposalKind.recordObservation.rawValue == 7)
        #expect(ProposalKind.tierAdvisory.rawValue == 8)
    }

    @Test("proposalKind decodes bits 0–5; reserved raws fall back to .newTunnel")
    func proposalKindField() {
        for kind in [ProposalKind.newTunnel, .mutateDrawer, .withdrawDrawer,
                     .newKGFact, .associationPromotion, .miningPatternAdjustment,
                     .actionProposal, .recordObservation, .tierAdvisory] {
            let p = sampleProposal(operationalBitmap: Int64(kind.rawValue))
            #expect(p.proposalKind == kind)
        }
        for raw in 9...63 {
            #expect(sampleProposal(operationalBitmap: Int64(raw)).proposalKind == .newTunnel)
        }
    }

    // MARK: - §2.4 ProposalTargetObjectType (bits 6–11)

    @Test("ProposalTargetObjectType raw values match cookbook §2.4")
    func targetObjectTypeRawValues() {
        #expect(ProposalTargetObjectType.drawer.rawValue == 0)
        #expect(ProposalTargetObjectType.tunnel.rawValue == 1)
        #expect(ProposalTargetObjectType.kgfact.rawValue == 2)
        #expect(ProposalTargetObjectType.association.rawValue == 3)
        #expect(ProposalTargetObjectType.noneBrandNew.rawValue == 4)
        #expect(ProposalTargetObjectType.ambientSample.rawValue == 5)
        #expect(ProposalTargetObjectType.systemState.rawValue == 6)
    }

    @Test("targetObjectType decodes bits 6–11; reserved raw 7 falls back to .drawer")
    func targetObjectTypeField() {
        for ty in [ProposalTargetObjectType.drawer, .tunnel, .kgfact, .association,
                   .noneBrandNew, .ambientSample, .systemState] {
            let p = sampleProposal(operationalBitmap: Int64(ty.rawValue) << 6)
            #expect(p.targetObjectType == ty)
        }
        #expect(sampleProposal(operationalBitmap: Int64(7) << 6).targetObjectType == .drawer)
    }

    // MARK: - §2.4 ProposalConfirmationSource (bits 12–17)

    @Test("ProposalConfirmationSource raw values + bit field match cookbook §2.4")
    func confirmationSourceField() {
        #expect(ProposalConfirmationSource.human.rawValue == 0)
        #expect(ProposalConfirmationSource.agent.rawValue == 1)
        #expect(ProposalConfirmationSource.automatedThreshold.rawValue == 2)
        #expect(ProposalConfirmationSource.actuator.rawValue == 3)
        for src in [ProposalConfirmationSource.human, .agent, .automatedThreshold, .actuator] {
            let p = sampleProposal(operationalBitmap: Int64(src.rawValue) << 12)
            #expect(p.confirmationSource == src)
        }
        #expect(sampleProposal(operationalBitmap: Int64(4) << 12).confirmationSource == .human)
    }

    // MARK: - §2.4 ProposalGeneratedByClass (bits 18–23)

    @Test("ProposalGeneratedByClass raw values + bit field match cookbook §2.4")
    func generatedByClassField() {
        #expect(ProposalGeneratedByClass.dreamingDaemon.rawValue == 0)
        #expect(ProposalGeneratedByClass.mcpAgent.rawValue == 1)
        #expect(ProposalGeneratedByClass.federationSync.rawValue == 2)
        #expect(ProposalGeneratedByClass.manual.rawValue == 3)
        #expect(ProposalGeneratedByClass.tierAggregator.rawValue == 4)
        for cls in [ProposalGeneratedByClass.dreamingDaemon, .mcpAgent,
                    .federationSync, .manual, .tierAggregator] {
            let p = sampleProposal(operationalBitmap: Int64(cls.rawValue) << 18)
            #expect(p.generatedByClass == cls)
        }
        #expect(sampleProposal(operationalBitmap: Int64(5) << 18).generatedByClass == .dreamingDaemon)
    }

    // MARK: - §2.4 ProposalConfidenceBucket (bits 24–29, scale-gapped)

    @Test("ProposalConfidenceBucket raw values match cookbook §2.4 (scale-gapped)")
    func confidenceBucketRawValues() {
        #expect(ProposalConfidenceBucket.null.rawValue == 0)
        #expect(ProposalConfidenceBucket.low.rawValue == 8)
        #expect(ProposalConfidenceBucket.medium.rawValue == 16)
        #expect(ProposalConfidenceBucket.high.rawValue == 32)
        #expect(ProposalConfidenceBucket.verified.rawValue == 48)
    }

    @Test("confidenceBucket decodes bits 24–29; scale-gap sentinels fall back to .null")
    func confidenceBucketField() {
        for bucket in [ProposalConfidenceBucket.null, .low, .medium, .high, .verified] {
            let p = sampleProposal(operationalBitmap: Int64(bucket.rawValue) << 24)
            #expect(p.confidenceBucket == bucket)
        }
        for raw in [1, 2, 4, 7, 9, 15, 17, 31, 33, 47, 49, 63] {
            #expect(sampleProposal(operationalBitmap: Int64(raw) << 24).confidenceBucket == .null)
        }
    }

    @Test("confidenceBucket Comparable orders by raw value")
    func confidenceBucketComparable() {
        #expect(ProposalConfidenceBucket.null < .low)
        #expect(ProposalConfidenceBucket.low < .medium)
        #expect(ProposalConfidenceBucket.medium < .high)
        #expect(ProposalConfidenceBucket.high < .verified)
    }
}
