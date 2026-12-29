#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing

@Suite struct FactExtractionHostRegistrationIntegrationTests {
    private static func loaders() -> ModelHostLoaders {
        var loaders = ModelHostLoaders()
        loaders.register(FactExtractionHostRegistration.registration)
        loaders.register(TinyExtractionOperation.operation(extractor: nil))
        return loaders
    }

    @Test(arguments: [
        ("gliclass-coreai", "coreai-gliclass-v1", true, true),
        ("gliclass-coreai", "coreai-gliclass-v1", false, false),
        ("llmlingua2-mbert-coreai", "llmlingua", false, false),
        ("arctic-finder-member-coreai", "arctic", false, true),
        ("arctic-template-selector-coreai", "arctic", false, true),
        ("judge", "fact-judge-v1", false, true),
    ])
    func backendLoaderSelection(_ row: (String, String, Bool, Bool)) {
        let assets = row.2 ? [ModelAsset(name: "member_manifest.json", path: "/member_manifest.json",
                                         sha256: String(repeating: "0", count: 64), bytes: 1)] : []
        let descriptor = ModelPackageDescriptor(packageID: "p", checkpointRevision: "r", assets: assets,
            tokenizerHash: "", architecture: row.0, precision: "fp16", backendABI: row.1, adapterVersion: "1",
            supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 1, outputLimit: 0,
            installedBytes: 1, estimatedPeakBytes: 1)
        #expect((Self.loaders().backendLoader(for: descriptor) != nil) == row.3)
        #expect(FactExtractionHostRegistration.registration.name == "fact-extraction-coreai")
    }

    @Test(arguments: ["extraction", "shapedPrompt", "health"])
    func operationSelection(_ kind: String) {
        let request = ModelRuntimeKit.MootAIProtocol.Request(protocolVersion: 6, requestID: 1,
            extraction: kind == "extraction" ? .object([:]) : nil,
            shapedPrompt: kind == "shapedPrompt" ? .object([:]) : nil,
            health: kind == "health" ? .init() : nil)
        #expect(Self.loaders().operation(for: request)?.name == (kind == "health" ? nil : "extraction"))
    }

    @Test("a GLiClass member's placement reaches the host",
          .enabled(if: ProcessInfo.processInfo.environment["MOOT_KGF_FINDERS_PACKAGE"]?.isEmpty == false,
                   "set MOOT_KGF_FINDERS_PACKAGE to an export's router/coreai/"))
    func finderLoadPlacement() async throws {
        let path = try #require(ProcessInfo.processInfo.environment["MOOT_KGF_FINDERS_PACKAGE"])
        let package = try FactFinderPackage(directory: URL(fileURLWithPath: path), runtime: "gliclass-coreai")
        let member = try #require(package.members.first { $0.variant.kind == .gliclass })
        let directory = member.seed.directory
        let model = directory.appendingPathComponent("selector.aimodel")
        var files: [(String, URL)] = []
        for path in try FileManager.default.subpathsOfDirectory(atPath: model.path) {
            let url = model.appendingPathComponent(path)
            if try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true {
                files.append(("model/" + path, url))
            }
        }
        files += ["tokenizer.json", "member_manifest.json"].map { ($0, directory.appendingPathComponent($0)) }
        let assets = try files.map { name, url in
            let data = try Data(contentsOf: url)
            return ModelAsset(name: name, path: url.path,
                sha256: SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined(), bytes: Int64(data.count))
        }
        let manifest = try #require(assets.first { $0.name == "member_manifest.json" })
        let tokenizer = try #require(assets.first { $0.name == "tokenizer.json" })
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: manifest.sha256, assets: assets,
            tokenizerHash: tokenizer.sha256, architecture: "gliclass-coreai", precision: "fp16",
            backendABI: "coreai-gliclass-v1", adapterVersion: "kgf-finders-selected-tiny-v2",
            supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 65_536, outputLimit: 0,
            installedBytes: installed, estimatedPeakBytes: installed * 3 + 268_435_456)
        let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
        let host = ModelHost(loaders: Self.loaders())
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let state = try #require(await host.loadStates().first { $0.model == descriptor.packageID })
        #expect(state.state == .running || state.state == .runningLower)
        #expect(state.unit != nil)
    }

    @Test("a judge's placement reaches the host",
          .enabled(if: ProcessInfo.processInfo.environment["MOOT_CROSS_ENCODER_JUDGE_V23_COREAI"]?.isEmpty == false,
                   "set MOOT_CROSS_ENCODER_JUDGE_V23_COREAI to a judge package"))
    func judgeLoadPlacement() async throws {
        let path = try #require(ProcessInfo.processInfo.environment["MOOT_CROSS_ENCODER_JUDGE_V23_COREAI"])
        let directory = URL(fileURLWithPath: path)
        let data = try Data(contentsOf: directory.appendingPathComponent(FactJudgePackage.manifestName))
        let json = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let digest = try #require(json["template_sha256"] as? String)
        let package = try FactJudgePackage(directory: directory, templateSHA256: digest)
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        let host = ModelHost(loaders: Self.loaders())
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: digest)
        let state = try #require(await host.loadStates().first { $0.model == descriptor.packageID })
        #expect(state.state == .running || state.state == .runningLower)
        #expect(state.unit != nil)
    }
}
#endif
