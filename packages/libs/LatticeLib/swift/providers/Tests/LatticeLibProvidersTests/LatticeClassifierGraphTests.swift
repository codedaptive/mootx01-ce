import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

@Suite struct LatticeClassifierGraphTests {
    @Test("the pinned FGZ graph identity")
    func pinnedGraphIdentity() {
        #expect(LatticeClassifierGraph.fgzArchitecture == "fdc-lattice-gliclass-fgz-coreai")
        #expect(LatticeClassifierGraph.loadLabel == "gliclass classifier")
        #expect(LatticeClassifierGraph.entrypoint == "main")
    }

    @Test("the unit each architecture prefers", arguments: [
        ("fdc-lattice-gliclass-fgz-coreai", ModelComputeUnit?.some(.neuralEngine)),
        ("fdc-lattice-gliclass-onnx", nil),
        ("gliclass-coreai", nil),
    ])
    func preferredUnit(_ architecture: String, _ unit: ModelComputeUnit?) {
        #expect(LatticeClassifierGraph.preferredUnit(for: architecture) == unit)
    }
}
