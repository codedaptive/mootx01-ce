// RecallShapePresetTests+RosterAndDefaults.swift
// RecallShapePresetTests: roster discovery, nil resolution and default weights (suite declared in RecallShapePresetTests.swift).

import Testing
import GeniusLocusKit

extension RecallShapePresetTests {
    @Test("balanced resolves to nil (the absence of steering)")
    func balancedIsNil() {
        #expect(RecallShape.preset("balanced") == nil)
    }

    @Test("an unknown name resolves to nil, indistinguishable from balanced")
    func unknownIsNil() {
        #expect(RecallShape.preset("no-such-preset") == nil)
        #expect(RecallShape.preset("") == nil)
    }

    @Test("every roster name is discoverable and resolves (no silent no-op)")
    func rosterIsDiscoverable() {
        for name in RecallShape.presetNames {
            if name == "balanced" {
                #expect(RecallShape.preset(name) == nil)
            } else {
                #expect(RecallShape.preset(name) != nil, "preset \(name) must resolve")
            }
        }
        // Roster: 26 base presets + 7 whole-record (conceptual, associative, consensus,
        // ri_forward, anti_redundant_ri, float-l2, float-dot) + 2 LSA (lsa_forward,
        // anti_redundant_lsa) = 35. Dense families (PPMI/NMF/FDC) are retired.
        let retiredPresets = ["ppmi_forward", "nmf_forward", "anti_redundant_nmf"]
        #expect(RecallShape.presetNames.count == 35)
        for retired in retiredPresets {
            #expect(!RecallShape.presetNames.contains(retired), "\(retired) is retired (dense families removed)")
            #expect(RecallShape.preset(retired) == nil)
            #expect(RecallShape.presetDescription(retired).isEmpty)
        }
        // `cross_encoder` is reserved (sheet §8), not implemented: absent from
        // the roster and unresolvable, so the tool rejects it as unknown.
        #expect(!RecallShape.presetNames.contains("cross_encoder"))
        #expect(RecallShape.preset("cross_encoder") == nil)
    }

    @Test("signal:vector defaults to 0; every other key defaults to 1.0")
    func defaultWeights() {
        #expect(RecallShape.defaultWeight(for: RecallShape.SignalKey.vector) == 0)
        #expect(RecallShape.defaultWeight(for: "bm25") == 1.0)
        #expect(RecallShape.defaultWeight(for: RecallShape.SignalKey.encoder) == 1.0)
        let empty = RecallShape()
        #expect(empty.weight(for: RecallShape.SignalKey.vector) == 0)
        #expect(empty.weight(for: RecallShape.DenseSignal.encoder) == 1.0)
        #expect(RecallShape.DenseSignal.key(forModelID: "minilm-l6-v2-w60") == RecallShape.DenseSignal.encoder)
    }

    @Test("signal:facts is a stage switch keyed by the facts.vectors signal id: default 1.0, not a budget column")
    func factsSignalKey() {
        #expect(RecallShape.SignalKey.facts == "signal:facts")
        #expect(RecallShape.defaultWeight(for: RecallShape.SignalKey.facts) == 1.0)
        #expect(!RecallShape.SignalKey.all.contains(RecallShape.SignalKey.facts))
        #expect(DrainStatus.factVectorsName == "facts.vectors")
    }
}
