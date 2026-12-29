import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

/// Pinned graph inputs shared with the `lattice-lib-providers` crate.
@Suite struct LatticeWindowInputsTests {
    @Test("window inputs pad ids, mark segments and average label spans")
    func windowInputs() throws {
        let shape = LatticeClassifierShape(labelCapacity: 2, sequenceLength: 8, temperature: 1, classTokenPooling: .average)
        let window = LatticeClassifierWindow(ids: [1, 50_368, 7, 50_368, 8, 50_369, 9],
            labelSpans: [1..<3, 3..<5], separator: 5)
        let inputs = try LatticeWindowInputs(window: window, shape: shape)
        #expect(inputs.ids == [1, 50_368, 7, 50_368, 8, 50_369, 9, 50_283])
        #expect(inputs.realTokens == 7)
        #expect(inputs.segments == [0, 0, 0, 0, 0, 1, 1, 1])
        #expect(inputs.pool == [0, 0.5, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0.5, 0, 0, 0])
        #expect(inputs.attentionMask == [1, 1, 1, 1, 1, 1, 1, 0])
        #expect(throws: RuntimeFailure.inferenceFailed) {
            try LatticeWindowInputs(window: window,
                shape: LatticeClassifierShape(labelCapacity: 1, sequenceLength: 8, temperature: 1, classTokenPooling: .average))
        }
    }
}
