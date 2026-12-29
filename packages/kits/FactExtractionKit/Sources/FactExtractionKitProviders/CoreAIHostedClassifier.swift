#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The Core AI packages this kit loads in the mootai child, built from their
/// admitted descriptors (`FactExtractionHostRegistration`): the judge, the
/// finder members and the standalone Arctic selector (FACTEXTRACTIONKIT_SPEC
/// § Models in the mootai child). LLMLingua is ModelRuntimeKit's own
/// registration (`LLMLinguaHostRegistration`), and the Tiny extractor is served
/// by its operation (`TinyExtractionOperation`).
public enum CoreAIHostedClassifier {
    /// Whether `descriptor` is a package this kit hosts: a judge, an Arctic
    /// finder member, the standalone Arctic selector, or a GLiClass finder
    /// member (`gliclass-coreai` listing `member_manifest.json`; GLiClass
    /// serves finder members only).
    public static func hosts(_ descriptor: ModelPackageDescriptor) -> Bool {
        descriptor.backendABI == FactJudgeRuntime.backendABI
            || ["arctic-finder-member-coreai", "arctic-template-selector-coreai"].contains(descriptor.architecture)
            || (descriptor.architecture == "gliclass-coreai"
                && descriptor.assets.contains { $0.name == "member_manifest.json" })
    }

    /// The backend of a hosted package: a judge over a fresh judge of
    /// `judge` (the package the descriptor was built from), an Arctic member
    /// or the standalone selector from its manifest's directory, a GLiClass
    /// finder member from its listed model and tokenizer.
    ///
    /// - Throws: `unsupportedPackage` for a package this does not host or a
    ///   judge without its package; the factories' failures.
    public static func backend(_ descriptor: ModelPackageDescriptor, judge: FactJudgePackage?) async throws
        -> any ModelRuntimeBackend {
        guard hosts(descriptor) else { throw RuntimeFailure.unsupportedPackage }
        if descriptor.backendABI == FactJudgeRuntime.backendABI {
            guard let judge else { throw RuntimeFailure.unsupportedPackage }
            do { return FactJudgeRuntimeBackend(judge: try judge.freshJudge()) }
            catch let failure as RuntimeFailure { throw failure } catch { throw RuntimeFailure.unsupportedPackage }
        }
        let arcticManifest = [
            "arctic-finder-member-coreai": ArcticMemberManifest.fileName,
            "arctic-template-selector-coreai": "selector_manifest.json"][descriptor.architecture]
        if let arcticManifest {
            guard let manifest = descriptor.assets.first(where: { $0.name == arcticManifest }) else {
                throw RuntimeFailure.assetMismatch
            }
            return try await CoreAIArcticSelectorFactory(
                directory: URL(fileURLWithPath: manifest.path).deletingLastPathComponent()).load(descriptor: descriptor)
        }
        let (model, tokenizer) = try descriptor.modelLocations()
        return try await CoreAIRuntimeClassifierFactory(modelURL: model, tokenizerURL: tokenizer).load(descriptor: descriptor)
    }

    /// The backend for one package a `classifierLoad` admits in the mootai
    /// child, after the host's loader has hashed every listed file again
    /// (`MootAIWire.backendLoader`): a judge's package is read again from its
    /// directory against `judgeTemplateSHA256`, and a package whose descriptor
    /// differs from the one sent is refused (`assetMismatch`).
    ///
    /// - Throws: `unsupportedPackage` for a package this does not host or a
    ///   judge without its template digest; the backend's failures.
    static func admitted(_ descriptor: ModelPackageDescriptor,
                         judgeTemplateSHA256: String?) async throws -> any ModelRuntimeBackend {
        guard hosts(descriptor) else { throw RuntimeFailure.unsupportedPackage }
        guard descriptor.backendABI == FactJudgeRuntime.backendABI else { return try await backend(descriptor, judge: nil) }
        guard let judgeTemplateSHA256,
              let manifest = descriptor.assets.first(where: { $0.name == "judge/" + FactJudgePackage.manifestName })
        else { throw RuntimeFailure.unsupportedPackage }
        let package: FactJudgePackage
        do {
            package = try FactJudgePackage(directory: URL(fileURLWithPath: manifest.path).deletingLastPathComponent(),
                                           templateSHA256: judgeTemplateSHA256)
        } catch let failure as RuntimeFailure { throw failure } catch { throw RuntimeFailure.unsupportedPackage }
        guard try FactJudgeRuntime.descriptor(package: package).packageID == descriptor.packageID else {
            throw RuntimeFailure.assetMismatch
        }
        return try await backend(descriptor, judge: package)
    }
}
#endif
