// InstallConvergence.swift
//
// The install routine: the machine steps a fresh `mootx01 install` leaves
// done, in one place that both `mootx01 install` and `mootx01 upgrade` call,
// so an upgraded machine is in the state a fresh install of the same version leaves.
//
// Steps, in order:
//   1. settings defaults: seed `config.json` with the computed defaults
//      (idempotent; an operator's value is never overwritten);
//   2. required models: every package of the required-model list placed and
//      verified in the share slot beside the installed binary (`RequiredModels`),
//      then the model notices file placed there (`ModelNotices`). Before the
//      estate steps, so the span encode backfill finds the encoder;
//   3. plugin packages: every host that already has a plugin directory is
//      rematerialized from THIS binary's embedded bundle, and an installed
//      Codex plugin refreshed (never creates an install for a host without one);
//   4. permission tiers: existing ARIA tool permissions in Claude Code's
//      settings: ask entries moved to their current default, the missing ones
//      added (only when entries already exist);
//   5. the estate hook: the caller's estate migration steps (upgrade), nothing
//      for install. A false verdict stops the routine before the restart;
//   6. agents restart: the background services restarted so they run this
//      binary (upgrade, unless --no-restart; install registers the services
//      itself, which starts them).
//
// What stays outside: the choices only an install makes (client picker,
// direct MCP entries, the depth for newly selected clients, the encryption
// opt-out, an existing database's disposition, service registration with its
// recorded vault and rider posture). An upgrade has no choices to apply and
// restarts the services from their existing registration rather than
// rewriting it.

import AriaMCP
import Foundation
import MootInstallerCore
import MootProductIdentity

struct InstallConvergence {
    /// One step, as a seam records it.
    enum Step: String, Equatable, Sendable {
        case settingsDefaults, requiredModels, pluginPackages, permissionTiers, estateSteps, agentsRestart
    }

    /// What a caller asks of the routine.
    struct Options: Equatable, Sendable {
        /// Run the agents restart (step 6).
        var restartAgents: Bool
        /// Run the permission tiers step (4); false for `install --no-permissions`.
        var migratePermissions: Bool
        /// Host ids step 3 leaves alone: the ones an install's own depth pass
        /// just applied.
        var skipPluginHosts: Set<String> = []
    }

    /// The step implementations: production calls `seedSettingsDefaults` below
    /// and the step functions in the InstallConvergence+ files, a test passes a recorder.
    struct Steps {
        var seedSettings: () -> Void
        /// Returns whether every required package verified or was installed.
        var requiredModels: () async -> Bool
        var pluginPackages: (_ skipping: Set<String>) -> Void
        var permissionTiers: () -> Void
        var restartAgents: () -> Void

        static func production(home: URL, binaryURL: URL, payloadDirectories: [URL]) -> Steps {
            Steps(
                seedSettings: { InstallConvergence.seedSettingsDefaults() },
                requiredModels: {
                    let settingsDirectory = MootProductIdentity.Storage.configurationDirectory
                    return await InstallConvergence.installRequiredModels(
                        modelsDirectory: MootProductIdentity.InstalledShare.modelsDirectory(executableURL: binaryURL),
                        payloadDirectories: payloadDirectories, settingsDirectory: settingsDirectory,
                        compile: MootAICompileRun.package(executableURL: binaryURL,
                            coreAIPrecision: MootProductIdentity.Settings.load(
                                configurationDirectory: settingsDirectory).factExtractionCoreAIPrecision))
                },
                pluginPackages: { skipping in InstallConvergence.convergePluginPackages(home: home, binaryPath: binaryURL.path, skipping: skipping) },
                permissionTiers: { InstallConvergence.migratePermissionTiers(home: home) },
                restartAgents: { InstallConvergence.restartAgents(home: home) })
        }
    }

    /// Run the routine. Returns the estate hook's verdict; a required-model
    /// refusal is reported by its step and does not stop the routine (the
    /// next install or upgrade retries it), as the other machine steps.
    @discardableResult
    static func run(_ options: Options, steps: Steps,
                    estateSteps: () async -> Bool = { true }) async -> Bool {
        steps.seedSettings()
        _ = await steps.requiredModels()
        steps.pluginPackages(options.skipPluginHosts)
        if options.migratePermissions { steps.permissionTiers() }
        guard await estateSteps() else { return false }
        if options.restartAgents { steps.restartAgents() }
        return true
    }

    /// Step 1. Seed the product settings file (`config.json`) with the
    /// computed default stats-store path when the key is absent (R6);
    /// a second run leaves an existing value untouched.
    static func seedSettingsDefaults() {
        let configDir = MootProductIdentity.Storage.configurationDirectory
        let seeded = MootProductIdentity.Settings.seedDefaultsIfAbsent(
            defaultStatsStorePath: MootPaths.daemonStatsStoreDefault(dataDir: configDir),
            configurationDirectory: configDir)
        if !seeded {
            // Non-fatal: the daemon and moot-mgr fall back to the same computed default when no setting is present.
            let text = "mootx01: warning: could not seed config.json\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
        }
    }
}
