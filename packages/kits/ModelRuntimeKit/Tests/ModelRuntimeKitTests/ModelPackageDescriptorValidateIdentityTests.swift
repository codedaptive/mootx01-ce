import Testing
import ModelRuntimeKit

@Suite("ModelPackageDescriptor.validateIdentity")
struct ModelPackageDescriptorValidateIdentityTests {
    @Test(arguments: [
        (name: "NFC and NFD spellings are distinct", first: "\u{00E9}.bin", second: "e\u{0301}.bin", accepted: true),
        (name: "byte-identical names are a duplicate", first: "\u{00E9}.bin", second: "\u{00E9}.bin", accepted: false)
    ])
    func validateIdentityComparesAssetNamesByUTF8Bytes(
        row: (name: String, first: String, second: String, accepted: Bool)
    ) throws {
        let assets = [
            ModelAsset(name: row.first, path: "/m/1", sha256: String(repeating: "c", count: 64), bytes: 1),
            ModelAsset(name: row.second, path: "/m/2", sha256: String(repeating: "d", count: 64), bytes: 2)
        ]
        func descriptor(packageID: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(
                packageID: packageID, checkpointRevision: "r", assets: assets, tokenizerHash: "",
                architecture: "arch", precision: "fp16", backendABI: "abi", adapterVersion: "a",
                supportedTaskKinds: ["k"], languages: ["en"], inputLimit: 8, outputLimit: 0,
                installedBytes: 3, estimatedPeakBytes: 1
            )
        }
        let packageID = try descriptor(packageID: "p").derivedPackageID()
        let package = descriptor(packageID: packageID)
        if row.accepted {
            try package.validateIdentity()
        } else {
            #expect(throws: RuntimeFailure.unsupportedPackage) {
                try package.validateIdentity()
            }
        }
    }

    @Test(arguments: [
        (name: "zero input refused", input: 0, output: 8, accepted: false),
        (name: "negative input refused", input: -1, output: 8, accepted: false),
        (name: "one input accepted", input: 1, output: 8, accepted: true),
        (name: "zero output accepted", input: 8, output: 0, accepted: true),
        (name: "negative output refused", input: 8, output: -1, accepted: false)
    ])
    func validateIdentityRefusesALimitOutOfRange(
        row: (name: String, input: Int, output: Int, accepted: Bool)
    ) throws {
        let assets = [ModelAsset(name: "model.bin", path: "/m/1", sha256: String(repeating: "c", count: 64), bytes: 1)]
        func descriptor(packageID: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(
                packageID: packageID, checkpointRevision: "r", assets: assets, tokenizerHash: "",
                architecture: "arch", precision: "fp16", backendABI: "abi", adapterVersion: "a",
                supportedTaskKinds: ["k"], languages: ["en"], inputLimit: row.input, outputLimit: row.output,
                installedBytes: 1, estimatedPeakBytes: 1
            )
        }
        let package = descriptor(packageID: try descriptor(packageID: "p").derivedPackageID())
        if row.accepted {
            try package.validateIdentity()
        } else {
            #expect(throws: RuntimeFailure.unsupportedPackage) {
                try package.validateIdentity()
            }
        }
    }

    @Test(arguments: [
        (name: "non-ASCII task kind refused", kinds: ["k", "\u{00E9}"], languages: ["en"], accepted: false),
        (name: "non-ASCII language refused", kinds: ["k"], languages: ["en", "\u{00E9}"], accepted: false),
        (name: "merge pair NFC first refused", kinds: ["\u{00E9}", "e\u{0301}"], languages: ["en"], accepted: false),
        (name: "merge pair NFD first refused", kinds: ["e\u{0301}", "\u{00E9}"], languages: ["en"], accepted: false),
        (name: "language merge pair NFC first refused", kinds: ["k"], languages: ["\u{00E9}", "e\u{0301}"], accepted: false),
        (name: "language merge pair NFD first refused", kinds: ["k"], languages: ["e\u{0301}", "\u{00E9}"], accepted: false),
        (name: "cross-field Kelvin sign refused", kinds: ["K"], languages: ["\u{212A}"], accepted: false),
        (name: "ASCII accepted", kinds: ["k", "classify"], languages: ["en", "fr"], accepted: true)
    ])
    func validateIdentityRefusesNonASCIITaskKindsAndLanguages(
        row: (name: String, kinds: [String], languages: [String], accepted: Bool)
    ) throws {
        let assets = [ModelAsset(name: "model.bin", path: "/m/1", sha256: String(repeating: "c", count: 64), bytes: 1)]
        func descriptor(packageID: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(
                packageID: packageID, checkpointRevision: "r", assets: assets, tokenizerHash: "",
                architecture: "arch", precision: "fp16", backendABI: "abi", adapterVersion: "a",
                supportedTaskKinds: Set(row.kinds), languages: Set(row.languages), inputLimit: 8, outputLimit: 0,
                installedBytes: 1, estimatedPeakBytes: 1
            )
        }
        let package = descriptor(packageID: try descriptor(packageID: "p").derivedPackageID())
        if row.accepted {
            try package.validateIdentity()
        } else {
            do {
                try package.validateIdentity()
                Issue.record("Expected unsupportedPackage for \(row.name)")
            } catch {
                #expect(error as? RuntimeFailure == .unsupportedPackage)
                #expect(String(describing: error) == "unsupportedPackage")
            }
        }
    }
}
