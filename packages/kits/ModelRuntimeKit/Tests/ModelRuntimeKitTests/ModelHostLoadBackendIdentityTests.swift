import Synchronization
import Testing
@testable import ModelRuntimeKit

@Suite("Model host backend identity")
struct ModelHostLoadBackendIdentityTests {
    @Test(arguments: [0, -1])
    func loadBackendRejectsNonpositiveInputLimit(inputLimit: Int) async throws {
        func descriptor(packageID: String, inputLimit: Int) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: packageID, checkpointRevision: "r", assets: [], tokenizerHash: "",
                architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
                supportedTaskKinds: ["classification"], languages: [], inputLimit: inputLimit, outputLimit: 0,
                installedBytes: 0, estimatedPeakBytes: 1)
        }
        let positiveID = try descriptor(packageID: "", inputLimit: 1).derivedPackageID()
        try descriptor(packageID: positiveID, inputLimit: 1).validateIdentity()
        let packageID = try descriptor(packageID: "", inputLimit: inputLimit).derivedPackageID()
        let package = descriptor(packageID: packageID, inputLimit: inputLimit)
        let called = Mutex(0)
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            called.withLock { $0 += 1 }
            return (RefusingRunBackend(packageID: packageID), nil)
        }))
        await #expect(throws: RuntimeFailure.unsupportedPackage) {
            _ = try await host.loadBackend(package, judgeTemplateSHA256: nil)
        }
        #expect(called.withLock { $0 } == 0)
    }
}
