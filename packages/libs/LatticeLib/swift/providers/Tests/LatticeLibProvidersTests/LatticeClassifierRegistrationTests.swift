#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

@Suite struct LatticeClassifierRegistrationTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let architecture: String; let precision: String; let matches: Bool
        var testDescription: String { "\(architecture) \(precision)" }
    }

    @Test("the FGZ registration matches the FGZ architecture only", arguments: [
        Row(architecture: "fdc-lattice-gliclass-fgz-coreai", precision: "fp16", matches: true),
        Row(architecture: "fdc-lattice-gliclass-onnx", precision: "fp16", matches: false),
        Row(architecture: "gliclass-coreai", precision: "fp16", matches: false),
        Row(architecture: "gliclass-coreai", precision: "fp32", matches: false),
        Row(architecture: "arctic-finder-member-coreai", precision: "fp32", matches: false),
        Row(architecture: "arctic-template-selector-coreai", precision: "fp32", matches: false),
    ])
    func fgzRegistration(_ row: Row) {
        let registration = LatticeClassifierRegistration.fgzRegistration
        let descriptor = LatticeProvidersTestSupport.descriptor(architecture: row.architecture,
            tasks: ["classification"], assets: [], precision: row.precision)
        #expect(registration.name == "fdc-lattice-gliclass-fgz-coreai")
        #expect(registration.matches(descriptor) == row.matches)
    }
}
#endif
