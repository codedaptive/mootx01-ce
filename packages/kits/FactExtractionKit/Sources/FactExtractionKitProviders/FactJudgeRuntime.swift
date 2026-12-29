import FactExtractionKit
import Foundation
import ModelRuntimeKit
import MootProductIdentity
import os

private let judgeLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "FactExtractionKitProviders")

/// The judge stage through the model runtime: a judge package is loaded,
/// charged and unloaded by `ModelRuntimeManager` as every finder member and
/// the extractor are, so its memory is in the ledger and an idle judge gives
/// way to the next model.
///
/// - A score is one classification (`RuntimeFactJudge`): the candidate and
///   the span travel as JSON in the request text, under the one label
///   `trueLabel`, and the backend (`FactJudgeRuntimeBackend`) answers that
///   label's score with the judge's confidence.
/// - The product factory builds the backend from the package the activation
///   validated (`FactJudgeBackendRegistry`): a fresh judge, whose Core AI
///   assets compile on its first score, in process or in the mootai child
///   (`CoreAIHostedClassifier.backend`). Unloading drops it.
///
/// Rust twin: `fact_extraction_kit_providers::fact_judge_runtime`.
public enum FactJudgeRuntime {
    /// The backend ABI every judge descriptor names; the product factory
    /// dispatches on it.
    public static let backendABI = "fact-judge-v1"
    /// The classification recipe a score request names.
    public static let taskRecipe = "fact-judge-score-v1"
    /// The one label a score request carries; its score is the confidence.
    public static let trueLabel = RuntimeLabel(id: "true", text: "true")
    /// Request text bound, in UTF-8 bytes: a candidate's fields and its span. The
    /// span budget counts content tokens (up to 2046), not bytes, so a span of long
    /// tokens can exceed this bound, and the runtime then refuses the request.
    public static let inputLimit = 64 * 1024
    /// How long a score may wait for admission and run: a judge's first score
    /// compiles its assets, so this is longer than a finder member's 60 s.
    public static let scoreSeconds: TimeInterval = 600

    /// The payload a score request carries in its text.
    struct Payload: Codable, Equatable {
        let template: String
        let variant: String?
        let fields: [String: String]
        let spanText: String
    }

    /// The runtime descriptor for `package`; a charge line (`chargeLogging`) goes to OSLog as a notice.
    public static func descriptor(package: FactJudgePackage) throws -> ModelPackageDescriptor {
        try descriptor(package: package) { line in judgeLog.notice("\(line, privacy: .public)") }
    }

    /// The runtime descriptor for `package`, passing `log` the one charge line when a model judge's
    /// measured peak is below its installed bytes; the sink is a parameter so a test can see the line.
    static func descriptor(package: FactJudgePackage, log: (String) -> Void) throws -> ModelPackageDescriptor {
        let receiptURL = ModelPackageReceipt.url(in: package.directory)
        let receiptPin = package.filesSHA256[ModelPackageReceipt.fileName]
        let receipt = statReceipt(at: receiptURL)
        let receiptBytes = receipt.present ? try readReceipt(at: receiptURL, pin: receiptPin) : nil
        // Sorted before the walk so that, with two bad files, the error thrown does not depend on
        // dictionary order (the Rust twin walks a BTreeMap).
        var assets = try package.filesSHA256.filter { $0.key != ModelPackageReceipt.fileName }
            .sorted { $0.key < $1.key }
            .map { try asset($0.key, sha256: $0.value, in: package.directory) }
        assets.append(try asset(FactJudgePackage.manifestName, sha256: package.identity, in: package.directory))
        if receipt.present, let receiptAsset = receiptAsset(at: receiptURL, size: receipt.size, pin: receiptPin,
                                                            bytes: receiptBytes) {
            assets.append(receiptAsset)
        }
        assets.sort { $0.name < $1.name }
        let installed = try assets.reduce(Int64(0)) { total, asset in
            let (sum, overflow) = total.addingReportingOverflow(asset.bytes)
            guard !overflow else { throw RuntimeFailure.unsupportedPackage }
            return sum
        }
        let measured = receiptBytes.flatMap { try? ModelPackageReceipt(data: $0) }?.measuredPeakBytes
        // The stub (no runtime) is charged its installed bytes; a model judge its measured peak when its
        // receipt parses and the peak is at least installed, else installed, with one log line
        // (chargeLogging) when the peak is below installed. The line names the package by its folder
        // (several packages share an architecture); the last path component only, never the full path.
        let peak = package.runtime == nil ? installed : chargeLogging(measuredPeakBytes: measured, installed: installed,
                                                                     label: "judge " + package.directory.lastPathComponent, log: log)
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: package.identity, assets: assets,
            tokenizerHash: "", architecture: package.architecture, precision: package.runtime ?? "none",
            backendABI: backendABI, adapterVersion: package.promptFormat, supportedTaskKinds: ["classification"],
            languages: ["en"], inputLimit: inputLimit, outputLimit: 0, installedBytes: installed, estimatedPeakBytes: peak)
        let result = ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
        try result.validateIdentity()
        return result
    }

    private static func asset(_ relative: String, sha256: String, in directory: URL) throws -> ModelAsset {
        let url = directory.appendingPathComponent(relative)
        guard let entry = try? FileManager.default.attributesOfItem(atPath: url.path),
              let size = entry[.size] as? NSNumber else {
            throw RuntimeFailure.assetMismatch
        }
        guard entry[.type] as? FileAttributeType == .typeRegular else { throw RuntimeFailure.unsupportedPackage }
        return ModelAsset(name: "judge/" + relative, path: url.path, sha256: sha256, bytes: size.int64Value)
    }

    private static func readReceipt(at url: URL, pin: String?) throws -> Data? {
        let data: Data
        do { data = try ModelReceiptFile.readBytes(at: url) }
        catch ModelPackageReceiptError.tampered { throw RuntimeFailure.unsupportedPackage }
        catch { return nil }
        if let pin, SelectorTemplatePackage.sha256(data) != pin { throw RuntimeFailure.assetMismatch }
        return data
    }

    /// The receipt entry, stat without following a link: absent only when nothing is there
    /// (not found). Any other stat failure is a present receipt of unknown size, which is still
    /// read, since only tampering refuses (SPEC § Measured-peak receipts of finder members and judges).
    private static func statReceipt(at url: URL) -> (present: Bool, size: Int64?) {
        do {
            let entry = try FileManager.default.attributesOfItem(atPath: url.path)
            return (true, (entry[.size] as? NSNumber)?.int64Value)
        } catch let error as CocoaError
                    where error.code == .fileReadNoSuchFile || (error.underlying as? POSIXError)?.code == .ENOENT {
            return (false, nil)
        } catch {
            return (true, nil)
        }
    }

    /// The receipt's asset in the descriptor. A pinned receipt is listed under its pin at `size`,
    /// or at 0 bytes when its stat failed (size unknown; the charge is installed when the bytes
    /// cannot be read). An unpinned receipt is listed only when its bytes were read, hashed from
    /// those bytes; otherwise there is no receipt asset.
    static func receiptAsset(at url: URL, size: Int64?, pin: String?, bytes: Data?) -> ModelAsset? {
        let name = "judge/" + ModelPackageReceipt.fileName
        if let pin {
            return ModelAsset(name: name, path: url.path, sha256: pin, bytes: size ?? 0)
        }
        guard let bytes else { return nil }
        return ModelAsset(name: name, path: url.path, sha256: SelectorTemplatePackage.sha256(bytes),
                          bytes: Int64(bytes.count))
    }
}
