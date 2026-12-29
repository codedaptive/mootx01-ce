import Foundation
import Testing
@testable import LocusKit

extension AssociationTests {
    // MARK: - §2.4 signal_sources_seen (bits 0–11, bitset)

    @Test("AssociationSignalSources bit values match cookbook §2.4")
    func signalSourcesBitValues() {
        #expect(AssociationSignalSources.coRecall.rawValue == 1 << 0)
        #expect(AssociationSignalSources.coConfirmed.rawValue == 1 << 1)
        #expect(AssociationSignalSources.dreamPairing.rawValue == 1 << 2)
        #expect(AssociationSignalSources.vectorSimilarity.rawValue == 1 << 3)
        #expect(AssociationSignalSources.sharedEntity.rawValue == 1 << 4)
        #expect(AssociationSignalSources.explicitHuman.rawValue == 1 << 5)
        #expect(AssociationSignalSources.fingerprintSimilarity.rawValue == 1 << 6)
        #expect(AssociationSignalSources.crossEstate.rawValue == 1 << 7)
        #expect(AssociationSignalSources.crossTier.rawValue == 1 << 8)
        #expect(AssociationSignalSources.actionOutcome.rawValue == 1 << 9)
    }

    @Test("signalSourcesSeen decodes each individual bit")
    func signalSourcesEachBit() {
        let members: [AssociationSignalSources] = [
            .coRecall, .coConfirmed, .dreamPairing, .vectorSimilarity,
            .sharedEntity, .explicitHuman, .fingerprintSimilarity,
            .crossEstate, .crossTier, .actionOutcome
        ]
        for member in members {
            let a = sampleAssociation(operationalBitmap: member.rawValue)
            #expect(a.signalSourcesSeen.contains(member))
        }
    }

    @Test("signalSourcesSeen is a bitset — multiple sources coexist")
    func signalSourcesBitset() {
        let raw = AssociationSignalSources.coRecall.rawValue
            | AssociationSignalSources.vectorSimilarity.rawValue
            | AssociationSignalSources.explicitHuman.rawValue
        let a = sampleAssociation(operationalBitmap: raw)
        #expect(a.signalSourcesSeen.contains(.coRecall))
        #expect(a.signalSourcesSeen.contains(.vectorSimilarity))
        #expect(a.signalSourcesSeen.contains(.explicitHuman))
        #expect(!a.signalSourcesSeen.contains(.crossTier))
    }

    @Test("signalSourcesSeen masks off the decay/arity axes (bits 12+)")
    func signalSourcesMasksHigherAxes() {
        // decay_class=Normal(32)<<12 and arity=NAry(1)<<18 must not leak
        // into the signal set.
        let raw = (Int64(32) << 12) | (Int64(1) << 18) | AssociationSignalSources.coRecall.rawValue
        let a = sampleAssociation(operationalBitmap: raw)
        #expect(a.signalSourcesSeen == .coRecall)
    }

    // MARK: - §2.4 decay_class (bits 12–17, scale-gapped)

    @Test("AssociationDecayClass raw values match cookbook §2.4 (scale-gapped)")
    func decayClassRawValues() {
        #expect(AssociationDecayClass.pinned.rawValue == 0)
        #expect(AssociationDecayClass.slow.rawValue == 16)
        #expect(AssociationDecayClass.normal.rawValue == 32)
        #expect(AssociationDecayClass.fast.rawValue == 48)
    }

    @Test("decayClass decodes bits 12–17; scale-gap sentinels fall back to .pinned")
    func decayClassField() {
        for cls in [AssociationDecayClass.pinned, .slow, .normal, .fast] {
            let a = sampleAssociation(operationalBitmap: Int64(cls.rawValue) << 12)
            #expect(a.decayClass == cls)
        }
        for raw in [1, 8, 15, 17, 31, 33, 47, 49, 63] {
            #expect(sampleAssociation(operationalBitmap: Int64(raw) << 12).decayClass == .pinned)
        }
    }

    @Test("decayClass Comparable orders by raw value (increasing decay speed)")
    func decayClassComparable() {
        #expect(AssociationDecayClass.pinned < .slow)
        #expect(AssociationDecayClass.slow < .normal)
        #expect(AssociationDecayClass.normal < .fast)
    }

    // MARK: - §2.4 arity (bits 18–19, contiguous)

    @Test("arity decodes bits 18–19; reserved raws fall back to .binary")
    func arityField() {
        #expect(AssociationArity.binary.rawValue == 0)
        #expect(AssociationArity.nAry.rawValue == 1)
        #expect(sampleAssociation(operationalBitmap: Int64(0) << 18).arity == .binary)
        #expect(sampleAssociation(operationalBitmap: Int64(1) << 18).arity == .nAry)
        #expect(sampleAssociation(operationalBitmap: Int64(2) << 18).arity == .binary)
        #expect(sampleAssociation(operationalBitmap: Int64(3) << 18).arity == .binary)
    }

    // MARK: - Composite operational round-trip (all three axes at once)

    /// signals = co_recall | shared_entity (bits 0,4) | decay=normal(32)<<12
    /// | arity=nAry(1)<<18. Each axis must decode independently with no
    /// bleed across the field boundaries.
    @Test("composite operational bitmap round-trips through all three §2.4 axes")
    func compositeOperational() {
        let raw: Int64 =
            AssociationSignalSources.coRecall.rawValue
            | AssociationSignalSources.sharedEntity.rawValue
            | (Int64(AssociationDecayClass.normal.rawValue) << 12)
            | (Int64(AssociationArity.nAry.rawValue) << 18)
        let a = sampleAssociation(operationalBitmap: raw)
        #expect(a.signalSourcesSeen.contains(.coRecall))
        #expect(a.signalSourcesSeen.contains(.sharedEntity))
        #expect(!a.signalSourcesSeen.contains(.coConfirmed))
        #expect(a.decayClass == .normal)
        #expect(a.arity == .nAry)
    }
}
