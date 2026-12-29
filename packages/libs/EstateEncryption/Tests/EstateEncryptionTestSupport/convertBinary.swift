import Foundation

/// The file name of the built binary, next to the `.xctest` bundle that runs these tests.
private let binaryName = "EstateEncryptionConvert"

/// A class in the test-support target, which links into the test bundle. `Bundle(for:)` maps a
/// class to the bundle whose image contains it, which under `swift test` is the `.xctest` bundle
/// that runs these tests. Swift Testing does not
/// add that bundle to `Bundle.allBundles`, so the lookup goes through this class instead.
private final class ConvertCLIBundleAnchor {}

/// Locates the built binary next to the `.xctest` bundle that runs these tests. That folder is
/// the `.build/<configuration>/` of whichever lane built it, so a lane with its own scratch path
/// finds its own binary. A missing binary throws; it never skips.
/// Internal to the support target on purpose: only runConvert.swift in this target uses it.
func convertBinary() throws -> URL {
    let bundle = Bundle(for: ConvertCLIBundleAnchor.self)
    guard bundle.bundleURL.pathExtension == "xctest" else {
        throw HarnessFailure(
            description: "the test image is in \(bundle.bundleURL.path), not an .xctest bundle, so the "
                + "convert binary cannot be located; run `\(buildTarget)`, which builds it before running "
                + "these tests")
    }
    let bin = bundle.bundleURL.deletingLastPathComponent().appendingPathComponent(binaryName)
    guard FileManager.default.isExecutableFile(atPath: bin.path) else {
        throw HarnessFailure(description: missingBinaryMessage(bin))
    }
    return bin
}
