import Foundation
import MootInstallerCore
import MootProductIdentity
import Testing
@testable import mootx01

/// The install routine both `mootx01 install` and `mootx01 upgrade` run, driven
/// through its seam (a recording step set), and the required-model list and
/// placement directory. Nothing here runs launchctl, a network fetch, or touches
/// the filesystem; the required-model step over real files is
/// RequiredModelStepTests in Mootx01CLIIntegrationTests.
@Suite("install routine and required models")
struct InstallConvergenceTests {
    /// Records each step the routine invokes, in order.
    final class Recorder: @unchecked Sendable {
        private let lock = NSLock()
        private var recorded: [InstallConvergence.Step] = []
        private(set) var skipped: Set<String> = []
        var steps: [InstallConvergence.Step] { lock.withLock { recorded } }
        func add(_ step: InstallConvergence.Step) { lock.withLock { recorded.append(step) } }
        var seam: InstallConvergence.Steps {
            InstallConvergence.Steps(
                seedSettings: { self.add(.settingsDefaults) },
                requiredModels: { self.add(.requiredModels); return true },
                pluginPackages: { skipping in self.lock.withLock { self.skipped = skipping }; self.add(.pluginPackages) },
                permissionTiers: { self.add(.permissionTiers) },
                restartAgents: { self.add(.agentsRestart) })
        }
    }

    @Test("upgrade runs the install routine: plugin convergence and the agents restart go through the seam, after the estate steps")
    func upgradeRunsTheInstallRoutine() async throws {
        let recorder = Recorder()
        let converged = await InstallConvergence.run(UpgradeCommand.installOptions(noRestart: false), steps: recorder.seam) {
            recorder.add(.estateSteps); return true
        }
        #expect(converged)
        #expect(recorder.steps == [.settingsDefaults, .requiredModels, .pluginPackages, .permissionTiers, .estateSteps, .agentsRestart])
    }

    @Test("upgrade --no-restart runs the routine without the restart; a failed estate hook stops before it")
    func noRestartAndFailedEstateStepsSkipTheRestart() async throws {
        let quiet = Recorder()
        await InstallConvergence.run(UpgradeCommand.installOptions(noRestart: true), steps: quiet.seam)
        #expect(quiet.steps == [.settingsDefaults, .requiredModels, .pluginPackages, .permissionTiers])
        let failed = Recorder()
        let converged = await InstallConvergence.run(UpgradeCommand.installOptions(noRestart: false), steps: failed.seam) { false }
        #expect(!converged)
        #expect(!failed.steps.contains(.agentsRestart))
    }

    @Test("--backfill-only and a transient estate do not run the install routine; a plain upgrade does")
    func backfillOnlyDoesNotRunTheInstallRoutine() {
        #expect(!UpgradeCommand.runsInstallRoutine(backfillOnly: true, transient: false))
        #expect(!UpgradeCommand.runsInstallRoutine(backfillOnly: false, transient: true))
        #expect(UpgradeCommand.runsInstallRoutine(backfillOnly: false, transient: false))
    }

    @Test("install's options: no restart, the depth pass's hosts skipped, permissions off under --no-permissions")
    func installOptionsReachTheSteps() async {
        let recorder = Recorder()
        await InstallConvergence.run(
            InstallConvergence.Options(restartAgents: false, migratePermissions: false, skipPluginHosts: ["claude-code"]),
            steps: recorder.seam)
        #expect(recorder.steps == [.settingsDefaults, .requiredModels, .pluginPackages])
        #expect(recorder.skipped == ["claude-code"])
    }

    @Test("the required-model list: four apple packages, five onnx packages on linux", arguments: ["apple", "linux"])
    func requiredSetNamesTheSpanEncoderAndTheOnnxPackages(_ platform: String) throws {
        let packages = try RequiredModels.packages(platform: platform)
        let ids = packages.map(\.id)
        let first = try #require(packages.first)
        if platform == "apple" {
            #expect(ids == ["arctic-embed-s-w60", "gliclass-instruct-edge-v1", "llmlingua2-mbert-v1",
                "ms-marco-minilm-l6-cross-v1"], "\(platform): \(ids)")
            #expect(first.pins.contains(RequiredModels.Pin(path: "ArcticEmbedS-embed.aimodel",
                sha256: "85553b9aefd99be043db336ba2941b389ee4a2387e6d7fbca2fa6033f42f099b", isDirectory: true)))
        } else {
            #expect(ids == ["arctic-embed-s-w60", "gliclass-instruct-edge-v1", "llmlingua2-mbert-v1",
                "minilm-l6-v2-w60", "ms-marco-minilm-l6-cross-v1"], "\(platform): \(ids)")
            #expect(first.pins.contains(RequiredModels.Pin(path: "ArcticEmbedS",
                sha256: "31e0ca8f9cefec4639d1d58e9007d84193032cf0dce266c223bd8a927bd687be", isDirectory: true)))
            try #require(packages.count == 5)
            let minilm = packages[3]
            #expect(minilm.pins.contains(RequiredModels.Pin(path: "MiniLM-L6-v2",
                sha256: "b808028465db4b0caf6820d3c2f52ff4ec6be42734e07d5ce8921c443c9e7ea7", isDirectory: true)))
            let cross = try #require(packages.last)
            #expect(cross.pins.contains(RequiredModels.Pin(path: "MsMarcoMinilmL6CrossV1",
                sha256: "d2315fc5201c2c82dd39125d648c3b151afd95339ceddc105198311f67b8183a", isDirectory: true)))
            #expect(packages.allSatisfy { $0.pins.allSatisfy { $0.path != "model.safetensors" } })
            #expect(RequiredModels.assetURL(first, repo: "codedaptive/mootx01-ce")?.absoluteString
                == "https://github.com/codedaptive/mootx01-ce/releases/download/models-arctic-embed-s-w60-v2/arctic-embed-s-w60-onnx-31e0ca8f.tar.gz")
            #expect(RequiredModels.assetURL(minilm, repo: "codedaptive/mootx01-ce")?.absoluteString
                == "https://github.com/codedaptive/mootx01-ce/releases/download/models-minilm-l6-v2-w60/minilm-l6-v2-w60-onnx.tar.gz")
            #expect(RequiredModels.assetURL(cross, repo: "codedaptive/mootx01-ce")?.absoluteString
                == "https://github.com/codedaptive/mootx01-ce/releases/download/models-ms-marco-minilm-l6-cross-v1/ms-marco-minilm-l6-cross-v1-onnx.tar.gz")
        }
    }

    @Test("the list parser refuses an escaping, backslash or drive path in an id or a pin")
    func listParserRefusesUnsafePaths() throws {
        let sha = String(repeating: "a", count: 64)
        for (id, pin) in [("../x", "v=\(sha)"), ("ok", "../v=\(sha)"), ("ok", "a\\b=\(sha)"), ("ok", "C:v=\(sha)"), ("a\\b", "v=\(sha)")] {
            #expect(throws: ModelInstallError.self, "\(id) \(pin)") {
                try RequiredModels.parse("\(id)\tlinux\tt\ta\t\(sha)\t\(pin)\n")
            }
        }
        #expect(try RequiredModels.parse("ok\tlinux\tt\ta\t\(sha)\tdir/v=\(sha)\n").count == 1)
    }

    /// The install routine's placement directory is the installed share of the
    /// installed binary, the same directory the resolver reads from the CLI and
    /// from the daemon provider bundle beside it.
    @Test("the install routine places required models where the bundle and the CLI resolve them")
    func requiredModelPlacementIsTheResolverDirectory() throws {
        let home = URL(fileURLWithPath: "/fixture-home", isDirectory: true)
        let binary = MootPaths.installedBinaryURL(homeDirectory: home)
        let bundleExe = DaemonBundle.bundleExecutableURL(homeDirectory: home)
        let placed = MootProductIdentity.InstalledShare.modelsDirectory(executableURL: binary)
        #expect(placed.path == "/fixture-home/.mootx01/share/mootx01/models")
        #expect(MootProductIdentity.InstalledShare.modelsDirectory(executableURL: bundleExe) == placed)
        #expect(RequiredModels.payloadModelsDirectories(besideBinary: binary).last == placed)
    }
}
