import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension GliclassMemberManifest {
    public static func forPackage(_ descriptor: ModelPackageDescriptor, runtime: String) throws -> GliclassMemberManifest {
        guard let asset = descriptor.assets.first(where: { $0.name == fileName }) else {
            throw RuntimeFailure.unsupportedPackage
        }
        do {
            return try GliclassMemberManifest(directory: URL(fileURLWithPath: asset.path).deletingLastPathComponent(), runtime: runtime)
        } catch { throw RuntimeFailure.unsupportedPackage }
    }
}
