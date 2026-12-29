#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

extension ProcessModelRuntime {
    static func finderMemberDescriptors(directory: URL) throws -> [ModelPackageDescriptor] {
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        do {
            return try package.members.map { member in
                member.variant.kind == .gliclass
                    ? try gliclassMemberDescriptor(directory: member.seed.directory)
                    : try arcticMemberDescriptor(directory: member.seed.directory)
            }
        } catch let failure as RuntimeFailure {
            throw FactExtractionError.invalidRequest("a finder member is refused (\(failure))")
        }
    }
}
#endif
