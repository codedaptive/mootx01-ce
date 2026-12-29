#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

extension ProcessModelRuntime {
    /// The judge package at `judgeDirectory`, validated against the library
    /// digest of the selector package the activation installs
    /// (`SelectorTemplatePackage.installedLibrary`), or nil when no judge is
    /// configured.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` for an invalid package;
    ///   fact extraction then stays off.
    static func judgePackage(_ judgeDirectory: URL?, selectorDirectory: URL) throws -> FactJudgePackage? {
        guard let judgeDirectory else { return nil }
        return try FactJudgePackage(directory: judgeDirectory,
            templateSHA256: SelectorTemplatePackage.installedLibrary(directory: selectorDirectory).digest)
    }

    /// The judge the extractor scores with: `package` through `manager`
    /// (`RuntimeFactJudge`), charged and loaded like every other
    /// backend. Its descriptor (`FactJudgeRuntime.descriptor`: every package
    /// file, the receipt's measured peak) is registered on the first score;
    /// `judgeBackends` keeps the package so the product factory can build the
    /// backend again after an idle unload. Nil without a judge package.
    static func runtimeJudge(_ package: FactJudgePackage?, manager: ModelRuntimeManager) throws -> (any FactJudge)? {
        guard let package else { return nil }
        let descriptor: ModelPackageDescriptor
        do { descriptor = try FactJudgeRuntime.descriptor(package: package); try requireFitsBudget(descriptor) }
        catch let failure as RuntimeFailure {
            throw FactExtractionError.invalidRequest("judge package is refused (\(failure))")
        }
        judgeBackends.register(package, for: descriptor.packageID)
        return RuntimeFactJudge(descriptor: descriptor, manager: manager)
    }

    /// The judge packages the activation validated, by descriptor package id:
    /// the product factory loads a judge only when its package is here, and
    /// hands the `mootai` child the library digest kept here, with which the
    /// child reads the package again.
    static let judgeBackends = FactJudgeBackendRegistry()

    /// The selected extractor's execution identity: unchanged without a
    /// judge, so a judge-off estate never re-extracts; with a judge, the
    /// judge package identity is appended, so adding or changing the judge
    /// re-extracts.
    static func judgedIdentity(_ identity: String, _ judge: FactJudgePackage?) -> String {
        guard let judge else { return identity }
        return identity + ":judge:" + judge.identity
    }
}
#endif
