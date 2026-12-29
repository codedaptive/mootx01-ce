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
    /// Verify `directory` against the install record at its root, when it
    /// has one (`InstalledModelPackage.verify`): exactly the listed files,
    /// each of its pinned size (checked before it is read) and sha256. A
    /// directory without a record is a hand-set package and is not checked
    /// here; the manager still verifies its descriptor before and after load.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` naming the difference.
    public static func verifyInstalledRecord(in directory: URL) throws {
        do {
            guard let record = try InstalledModelPackage.read(directory: directory) else { return }
            try record.verify(directory: directory)
        } catch let error as InstalledModelPackageError {
            throw FactExtractionError.invalidRequest("installed model package refused: \(error.reason)")
        }
    }

    /// The `fact_extraction` keys that select a placed package of `kind` at
    /// `directory`: `selector_package` for a finder, `judge_package` for a
    /// judge, `coreai_asset` (its one `.aimodel` directory) and
    /// `coreai_tokenizer` for an extractor. A base or adapter has no key.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` for an unknown kind, or an
    ///   extractor package without exactly one `.aimodel` directory.
    public static func installedPackageKeys(kind: String, directory: URL) throws -> [String: String] {
        switch kind {
        case "base", "adapter": return [:]
        case "finder": return ["selector_package": directory.path]
        case "judge": return ["judge_package": directory.path]
        case "extractor":
            let (asset, tokenizer) = try extractorFiles(in: directory)
            return ["coreai_asset": asset.path, "coreai_tokenizer": tokenizer.path]
        default: throw FactExtractionError.invalidRequest("unsupported model package kind \(kind)")
        }
    }

    static func installedPackageRoot(assetURL: URL) -> URL? {
        let parent = assetURL.deletingLastPathComponent()
        return [parent, parent.deletingLastPathComponent()].first { directory in
            let record = directory.appendingPathComponent(InstalledModelPackage.fileName)
            return (try? FileManager.default.attributesOfItem(atPath: record.path)) != nil
        }
    }

    static func extractorFiles(in directory: URL) throws -> (URL, URL) {
        let root = try extractorRoot(in: directory)
        let assets = try aimodelNames(in: root)
        guard assets.count == 1 else {
            throw FactExtractionError.invalidRequest("an extractor package holds exactly one .aimodel directory")
        }
        return (root.appendingPathComponent(assets[0], isDirectory: true), root.appendingPathComponent("tokenizer.json"))
    }

    private static func extractorRoot(in directory: URL) throws -> URL {
        guard try aimodelNames(in: directory).isEmpty else { return directory }
        let fm = FileManager.default
        let folders = try fm.contentsOfDirectory(atPath: directory.path).filter { name in
            (try? fm.attributesOfItem(atPath: directory.appendingPathComponent(name).path)[.type] as? FileAttributeType) == .typeDirectory
        }
        return folders.count == 1 ? directory.appendingPathComponent(folders[0], isDirectory: true) : directory
    }

    private static func aimodelNames(in directory: URL) throws -> [String] {
        try FileManager.default.contentsOfDirectory(atPath: directory.path).filter { $0.hasSuffix(".aimodel") }
    }

    /// Verify the install record, then validate the package by kind. Checking an
    /// adapter against a base stays at load.
    ///
    /// - Returns: The weights ID stated by an extractor's export receipt, the bare
    ///   weights digest for a base (`checkpoint_sha256`) or adapter (SHA-256 of
    ///   `adapter.safetensors`), or nil otherwise.
    public static func validateInstalledPackage(kind: String, directory: URL, selectorDirectory: URL?,
                                                coreAIPrecision: String? = nil) throws -> String? {
        func refuse(_ reason: String) -> FactExtractionError { .invalidRequest(reason) }
        let record: InstalledModelPackage
        do {
            guard let read = try InstalledModelPackage.read(directory: directory) else {
                throw refuse("installed model package has no install record")
            }
            record = read
            try record.verify(directory: directory)
        } catch let error as InstalledModelPackageError { throw refuse(error.reason) }
        switch kind {
        case "finder":
            _ = try finderMemberDescriptors(directory: directory)
            return nil
        case "judge":
            let judge = try judgeDescriptor(directory: directory, selectorDirectory: selectorDirectory)
            do { try requireFitsBudget(judge.descriptor) }
            catch let failure as RuntimeFailure { throw refuse("the judge package is refused (\(failure))") }
            return nil
        case "extractor":
            let (asset, tokenizer) = try extractorFiles(in: directory)
            guard CoreAITinyPackage.precision(setting: coreAIPrecision, assetURL: asset) != nil else {
                throw refuse(CoreAITinyPackage.missingPrecisionReason)
            }
            let weightsID: String?
            do { weightsID = try NuExtractReceiptFields.read(at: NuExtractExportReceipt.url(beside: asset))?.fields.weightsID }
            catch { throw refuse("the export receipt is refused: \(refusalReason(error))") }
            do {
                _ = try tinyDescriptor(assetURL: asset, tokenizerURL: tokenizer,
                                       modelVersion: FactExtractorBuilder.bundledModelVersion, coreAIPrecision: coreAIPrecision)
            } catch let failure as RuntimeFailure { throw refuse("the extractor package is refused (\(failure))") }
            return weightsID
        case "base": return try validateBasePackage(directory: directory)
        case "adapter": return try validateAdapterPackage(directory: directory)
        default:
            throw refuse("unsupported model package kind \(kind)")
        }
    }

    /// An error's own reason: a
    /// `FactExtractionError`'s message without its case, a `RuntimeFailure`'s
    /// case name (`assetMismatch`), an install record's reason.
    public static func refusalReason(_ error: any Error) -> String {
        switch error {
        case let error as FactExtractionError:
            switch error {
            case .unavailable(let reason), .invalidRequest(let reason), .inferenceFailed(let reason),
                 .malformedResponse(let reason), .needsSubdivision(let reason), .timedOut(let reason): return reason
            }
        case let failure as RuntimeFailure: return "\(failure)"
        case let error as InstalledModelPackageError: return error.reason
        default: return "\(error)"
        }
    }
}
#endif
