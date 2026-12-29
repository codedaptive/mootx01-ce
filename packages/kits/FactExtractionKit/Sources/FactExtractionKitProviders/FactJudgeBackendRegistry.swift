import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The judge packages an activation validated, by their descriptor's package
/// id, for the product factory. The package is kept whole, so
/// `judgeTemplateSHA256(for:)` supplies the library digest sent to the shared
/// mootai child (`judge_template_sha256` in the Rust twin).
/// `FactExtractionHostRegistration` revalidates the package against that digest
/// before building a backend over a fresh judge (`CoreAIHostedClassifier.backend`).
public final class FactJudgeBackendRegistry: @unchecked Sendable {
    private let lock = NSLock()
    private var packages: [String: FactJudgePackage] = [:]

    public init() {}

    /// Keeps `package` for `packageID`; a later activation's package replaces it.
    public func register(_ package: FactJudgePackage, for packageID: String) {
        lock.withLock { packages[packageID] = package }
    }

    /// The package registered for `packageID`, or nil.
    public func package(for packageID: String) -> FactJudgePackage? {
        lock.withLock { packages[packageID] }
    }

    /// The `templateSHA256` of the package registered for `descriptor`'s package
    /// id, or nil when none is. Rust twin: `FactJudgeBackendRegistry::judge_template_sha256`.
    public func judgeTemplateSHA256(for descriptor: ModelPackageDescriptor) -> String? {
        lock.withLock { packages[descriptor.packageID]?.templateSHA256 }
    }
}
