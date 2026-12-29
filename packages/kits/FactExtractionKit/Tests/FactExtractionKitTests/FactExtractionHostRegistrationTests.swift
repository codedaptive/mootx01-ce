#if os(macOS) && canImport(CoreAI)
import Foundation
import FactExtractionKit
import FactExtractionKitTestSupport
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

/// A judge's admission through this kit's registration on the mootai child's
/// host: the package is read again under the library digest the parent sends
/// (FACTEXTRACTIONKIT_SPEC § Models in the mootai child).
@Suite struct FactExtractionHostRegistrationTests {
    private static let load = FactExtractionHostRegistration.registration.load

    private static func judgePackage(files: [String: String] = [:]) throws -> (root: URL, descriptor: ModelPackageDescriptor) {
        let root = try FactJudgeStageVector.package(["files": files])
        let package = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        return (root, try FactJudgeRuntime.descriptor(package: package))
    }

    private static func copy(_ descriptor: ModelPackageDescriptor, languages: Set<String>? = nil,
                             packageID: String? = nil, assets: [ModelAsset]? = nil,
                             installedBytes: Int64? = nil) throws -> ModelPackageDescriptor {
        func build(_ id: String) -> ModelPackageDescriptor {
            ModelPackageDescriptor(packageID: id, checkpointRevision: descriptor.checkpointRevision,
                assets: assets ?? descriptor.assets, tokenizerHash: descriptor.tokenizerHash, architecture: descriptor.architecture,
                precision: descriptor.precision, backendABI: descriptor.backendABI, adapterVersion: descriptor.adapterVersion,
                supportedTaskKinds: descriptor.supportedTaskKinds, languages: languages ?? descriptor.languages,
                inputLimit: descriptor.inputLimit, outputLimit: descriptor.outputLimit,
                installedBytes: installedBytes ?? descriptor.installedBytes, estimatedPeakBytes: descriptor.estimatedPeakBytes)
        }
        return build(try packageID ?? build("").derivedPackageID())
    }

    /// A digest-admitted judge backend scores every stage fixture candidate like the package judge.
    @Test("a judge package loads through the registration under the template digest it was built with")
    func aJudgePackageLoadsUnderItsDigest() async throws {
        let (root, descriptor) = try Self.judgePackage()
        defer { try? FileManager.default.removeItem(at: root) }
        let loaded = try await Self.load(descriptor, FactJudgeStageVector.digest())
        #expect(loaded.0 is FactJudgeRuntimeBackend)
        let package = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        for span in FactJudgeStageVector.spans() {
            for template in span.templates {
                let candidate = FactJudgeCandidate(template: template, variant: nil, fields: [:])
                let payload = FactJudgeRuntime.Payload(template: template, variant: nil, fields: [:], spanText: span.text)
                let encoder = JSONEncoder(); encoder.outputFormatting = [.sortedKeys]
                let request = ClassificationRequest(requestID: UUID(), text: String(decoding: try encoder.encode(payload), as: UTF8.self),
                    labels: [FactJudgeRuntime.trueLabel], multiLabel: true, taskRecipe: FactJudgeRuntime.taskRecipe,
                    limit: 1, deadline: Date().addingTimeInterval(60))
                let response = try await loaded.0.classify(request)
                let score = try #require(response.scores.first).value
                #expect(FactJudgment.local(confidence: score) == (try await package.judge.judge(candidate, spanText: span.text, source: .localOnly)))
            }
        }
    }

    @Test func aJudgeWithAReceiptAsItsModelIsNotAdmitted() async throws {
        let (root, descriptor) = try Self.judgePackage(files: [
            "tokenizer.json": "{}",
            "export-receipt.json": #"{"schema_version":1,"measured_peak_bytes":1000000000}"#
        ])
        defer { try? FileManager.default.removeItem(at: root) }
        let digest = FactJudgeStageVector.digest()
        let url = root.appendingPathComponent(FactJudgePackage.manifestName)
        var manifest = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        manifest["architecture"] = "cross-encoder-judge-v1"
        manifest["runtime"] = "coreai"
        manifest["prompt_format"] = "cross-encoder-nli-chunkmax-v1"
        manifest["files"] = ["model": "export-receipt.json", "tokenizer": "tokenizer.json"]
        manifest["max_tokens"] = 512
        let bytes = try JSONSerialization.data(withJSONObject: manifest)
        try bytes.write(to: url)

        var assets = descriptor.assets
        let index = try #require(assets.firstIndex { $0.name == "judge/judge_manifest.json" })
        let asset = assets[index]
        assets[index] = ModelAsset(name: asset.name, path: asset.path, sha256: FactJudgeStageVector.sha(bytes),
                                   bytes: Int64(bytes.count))
        let changed = try Self.copy(descriptor, assets: assets, installedBytes: assets.reduce(0) { $0 + $1.bytes })
        try changed.validateAssets()
        #expect(throws: FactExtractionError.invalidRequest("judge package role names the export receipt")) {
            _ = try FactJudgePackage(directory: root, templateSHA256: digest)
        }
        await #expect(throws: RuntimeFailure.unsupportedPackage) {
            _ = try await Self.load(changed, digest)
        }
    }

    @Test("a judge loaded with no template digest, or with another one, is an unsupported package")
    func aJudgeWithoutItsDigestIsUnsupported() async throws {
        let (root, descriptor) = try Self.judgePackage()
        defer { try? FileManager.default.removeItem(at: root) }
        await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await Self.load(descriptor, nil) }
        await #expect(throws: RuntimeFailure.unsupportedPackage) {
            _ = try await Self.load(descriptor, "not-the-library-digest")
        }
    }

    @Test("a judge descriptor whose packageID is changed fails the identity check first, as unsupported")
    func aChangedPackageIDFailsTheIdentityCheck() async throws {
        let (root, descriptor) = try Self.judgePackage()
        defer { try? FileManager.default.removeItem(at: root) }
        let changed = try Self.copy(descriptor, packageID: "changed")
        await #expect(throws: RuntimeFailure.unsupportedPackage) {
            _ = try await Self.load(changed, FactJudgeStageVector.digest())
        }
    }

    @Test("a self-consistent descriptor that names another judge's package is an asset mismatch")
    func aDescriptorOfAnotherJudgeIsAssetMismatch() async throws {
        let (root, descriptor) = try Self.judgePackage()
        defer { try? FileManager.default.removeItem(at: root) }
        let other = try Self.copy(descriptor, languages: ["fr"])
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await Self.load(other, FactJudgeStageVector.digest())
        }
    }
}
#endif
