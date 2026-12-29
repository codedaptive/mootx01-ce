import Foundation
import Testing
@testable import ModelRuntimeKit

extension InstalledModelPackageTests {
    @Test("A weights ID is a name and its digest")
    func weightsIDs() {
        #expect(ModelWeightsID.isValid("finders/q4/onnx@\(Self.digest)"))
        #expect(ModelWeightsID.isValid("a@\(Self.digest)"))
        for bad in ["", Self.digest, "@\(Self.digest)", "name@\(Self.digest.dropFirst())", "name@\(Self.digest.uppercased())",
                    "na me@\(Self.digest)", String(repeating: "a", count: 201) + "@\(Self.digest)"] {
            #expect(!ModelWeightsID.isValid(bad), "\(bad)")
        }
    }
}
