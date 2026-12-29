#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import ModelRuntimeKit
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Suite("mootai child configuration")
struct MootAIChildConfigurationTests {
    /// An install layout under a fresh root: `bin/mootx01` and, beside it, a
    /// `bin/mootai` that exits at once; `config.json` holds the `mootai` settings.
    static func layout() throws -> (root: URL, binary: URL, mootai: URL) {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("mootai-configuration-\(UUID().uuidString)")
        do {
            let bin = root.appendingPathComponent("bin")
            try fm.createDirectory(at: bin, withIntermediateDirectories: true)
            let mootai = bin.appendingPathComponent("mootai")
            try "#!/bin/sh\nexit 0\n".write(to: mootai, atomically: true, encoding: .utf8)
            try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: mootai.path)
            try JSONSerialization.data(withJSONObject: ["mootai": ["idle_seconds": 30, "maximum_requests": 7]])
                .write(to: root.appendingPathComponent("config.json"))
            return (root, bin.appendingPathComponent("mootx01"), mootai)
        } catch {
            // The caller never receives the root on a throw, so this block deletes it.
            try? fm.removeItem(at: root)
            throw error
        }
    }

    @Test("the child's executable is the mootai beside the product binary and its limits are the mootai settings")
    func theChildIsConfiguredFromTheInstallAndTheSettings() throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let configuration = ProcessModelRuntime.mootAIChildConfiguration(
            settings: MootProductIdentity.Settings.load(configurationDirectory: layout.root), executableURL: layout.binary)
        #expect(configuration.executableURL == MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: layout.binary))
        #expect(configuration.executableURL.path == layout.mootai.path)
        #expect(configuration.limits == MootAIChildLimits(idleSeconds: 30, maximumRequests: 7))
        // Unset settings take the defaults.
        let empty = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-unset-\(UUID().uuidString)")
        #expect(ProcessModelRuntime.mootAIChildConfiguration(
            settings: MootProductIdentity.Settings.load(configurationDirectory: empty), executableURL: layout.binary).limits
            == .standard)
    }

    @Test("the install puts that child in the slot, keeps it, and the product factory's hosted load runs in it")
    func theHostedPathRunsInTheInstalledChild() async throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let models = layout.root.appendingPathComponent("models")
        try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
        let (fdc, _, _) = try otherCoreAIDescriptors(in: models)
        // An empty slot: the hosted path has no backend.
        let slot = ProcessModelRuntime.MootAIChildSlot()
        await #expect(throws: RuntimeFailure.unavailableBackend) {
            _ = try await productFactory(slot).load(descriptor: fdc)
        }
        let child = try #require(ProcessModelRuntime.installMootAIChild(settingsDirectory: layout.root,
                                                                         executableURL: layout.binary, into: slot))
        #expect(child.executableURL.path == layout.mootai.path)
        #expect(slot.child === child)
        // A second install keeps the first child.
        #expect(ProcessModelRuntime.installMootAIChild(settingsDirectory: layout.root,
            executableURL: URL(fileURLWithPath: "/nonexistent/mootx01"), into: slot) === child)
        // The stub mootai exits without answering, so the load fails, after the child was started for it.
        await #expect(throws: (any Error).self) {
            _ = try await productFactory(slot).load(descriptor: fdc)
        }
        #expect(await child.childLaunches() >= 1)
    }

    @Test("with no mootai beside the product binary nothing is installed")
    func noMootAIInstallsNothing() throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        try FileManager.default.removeItem(at: layout.mootai)
        let slot = ProcessModelRuntime.MootAIChildSlot()
        #expect(ProcessModelRuntime.installMootAIChild(settingsDirectory: layout.root, executableURL: layout.binary,
                                                        into: slot) == nil)
        #expect(slot.child == nil)
    }

    /// `sections` added to the `config.json` under `root`, beside its `mootai` settings.
    static func addToConfig(_ root: URL, _ sections: [String: Any]) throws {
        let config = root.appendingPathComponent("config.json")
        let existing = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: config)) as? [String: Any])
        try JSONSerialization.data(withJSONObject: existing.merging(sections) { $1 }).write(to: config)
    }

    /// The three activations that install the child each install it from the
    /// `mootai` beside the executable their caller names, into the slot the
    /// test names, so no other test's install can answer for theirs.
    @Test("the lattice builder installs the child from the mootai beside the executable its caller names")
    func latticeBuilderInstallsBesideItsExecutable() throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let models = layout.root.appendingPathComponent("models")
        try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
        _ = try otherCoreAIDescriptors(in: models)
        try Self.addToConfig(layout.root, [
            "fact_extraction": ["classifier_coreai_asset": models.appendingPathComponent("gliclass-edge-fp32.aimodel").path,
                                "classifier_tokenizer": models.appendingPathComponent("tokenizer.json").path,
                                "classifier_version": "v1"],
            "fdc_scoring": ["enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5,
                            "quality_rank": 1]])
        let slot = ProcessModelRuntime.MootAIChildSlot()
        _ = try #require(LatticeScorerBuilder.build(settingsDirectory: layout.root, executableURL: layout.binary,
                                                    mootai: slot))
        let child = try #require(slot.child, "the lattice builder installed no mootai child")
        #expect(child.executableURL.path == layout.mootai.path)
    }

    @Test("the recall builder installs the child from the mootai beside the executable its caller names",
          arguments: [("w8a16", "mbert-w8a16.aimodel"), ("fp16", "mbert-ne-fp16.aimodel")])
    func recallBuilderInstallsBesideItsExecutable(precision: String, asset: String) throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let models = layout.root.appendingPathComponent("models")
        try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
        _ = try otherCoreAIDescriptors(in: models)
        try Self.addToConfig(layout.root, ["recall_compression": [
            "enabled": true, "model": "mbert", "precision": precision, "version": "v1",
            "coreai_asset": models.appendingPathComponent(asset).path,
            "tokenizer_json": models.appendingPathComponent("tokenizer.json").path,
            "budget_tokenizer": models.appendingPathComponent("cl100k_base.tiktoken").path]])
        let slot = ProcessModelRuntime.MootAIChildSlot()
        _ = try #require(RecallCompressionBuilder.build(settingsDirectory: layout.root, executableURL: layout.binary,
            physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory, mootai: slot))
        let child = try #require(slot.child, "the recall builder installed no mootai child for \(precision)")
        #expect(child.executableURL.path == layout.mootai.path)
    }

    @Test("the fact extractor builder installs the child from the mootai beside the executable its caller names for NuExtract")
    func factExtractorBuilderInstallsBesideItsExecutable() throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        // No Tiny is installed under this root, so no extractor is built; the
        // child is installed before the Tiny is looked for.
        _ = FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
            settingsDirectory: layout.root, preferences: .unset, executableURL: layout.binary, mootai: slot,
            observer: nil, log: { _ in }, jevTransport: URLSessionJevTransport(), jevKeySource: nil)
        let child = try #require(slot.child, "the fact extractor builder installed no mootai child")
        #expect(child.executableURL.path == layout.mootai.path)
    }
}
#endif
