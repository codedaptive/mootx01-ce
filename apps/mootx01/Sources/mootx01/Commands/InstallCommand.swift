// InstallCommand.swift
// Over 150 lines on purpose: source-text tests (InstallerTests, CensusSiteGateSourceTests, InstallStaleDeclarationKeyProviderSourceTests, UpgradeCommandSourceTests, EstatePostureCallSiteTests) read run, installDaemonBundleIfPresent, censusSentence and the stored properties in this file by path; they stay here.
//
// Wire mootx01 into one or more MCP clients. ARIA tool permissions are opt-in.
// Mirrors the install surface of popular MCP server CLIs (e.g. @modelcontextprotocol).

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity

struct InstallCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "install",
        abstract: "Wire mootx01 into MCP clients."
    )

    @Option(name: .long, help: "Comma-separated client ids to install (e.g. claude,cursor). Default: interactive picker.")
    var target: String?

    @Option(name: .long, help: "Config scope: 'global' (default) or 'local' (project .mcp.json for Claude Code).")
    var location: String = "global"

    @Option(name: .long, help: "Integration depth applied to every selected client: 'server' (MCP only), 'skills' (server + mootx01-memory skill), or 'plugin' (server + native plugin). Default: prompt when interactive, else 'plugin'. Plugin falls back to skills on hosts without a plugin format.")
    var mode: String?

    @Flag(name: .shortAndLong, help: "Skip prompts; auto-detect and install all present clients.")
    var yes: Bool = false

    @Flag(name: .long, help: "Write EVERY ARIA MCP tool to settings.json permissions.allow (full auto-approval, including destructive tools). Default is a tiered write: reads, additive writes and memory edits allowed, other changes to existing state ask, destructive purges denied.")
    var grantPermissions: Bool = false

    @Flag(name: .long, help: "Do not write to settings.json at all (skips the default tiered permissions).")
    var noPermissions: Bool = false

    @Flag(name: .long, help: "Skip binary placement (the copy to ~/.mootx01/bin + PATH wrapper). Use when a package manager (Homebrew, apt) already placed the binary on PATH.")
    var noPlace: Bool = false

    @Flag(name: .long, help: "Skip installing the moot-mgr management console as a background launchd service (macOS).")
    var noManager: Bool = false

    @Flag(name: .long, help: "Use direct stdio client wiring (`mootx01 serve`) and skip registering the resident HTTP daemon as a background service. Stop an already-running resident for socket-free MCP operation.")
    var noDaemon: Bool = false

    @Flag(name: .long, help: "Enable Vault MCP tools (moot_vault_*): expose export/import/status/reconcile/job on the MCP surface. Default behavior when neither --vault-on nor --vault-off is specified.")
    var vaultOn: Bool = false

    @Flag(name: .long, help: "Hide Vault MCP tools (moot_vault_*) from the MCP surface. For a more secure install position that disables import/export. Use --vault-on to re-enable.")
    var vaultOff: Bool = false

    @Flag(name: .long, help: "Create the default estate WITHOUT at-rest encryption. The estate database is stored unencrypted. Default is encrypted (SQLCipher whole-database, key held in the Keychain). Run `mootx01 upgrade` at any time to encrypt an unencrypted estate.")
    var noEncrypt: Bool = false

    @Flag(name: .long, help: "Disable the on-device subject rider (Apple Intelligence miniLLM writing one-line subjects for imported/legacy memories during dreaming). Default is ON where the on-device model is available; this flag turns it off for the resident daemon.")
    var subjectRiderOff: Bool = false

    @Flag(name: .long, help: "When an estate database already exists: adopt it as the default estate and reset the moot-mgr history store (no prompt).")
    var reuseDb: Bool = false

    @Flag(name: .long, help: "When an estate database already exists: move it and the moot-mgr history to the Trash so a fresh database is created on first serve. Destructive — asks for a typed confirmation unless --yes.")
    var replaceDb: Bool = false

    func run() async throws {
        let now = Date()
        let home = FileManager.default.homeDirectoryForCurrentUser
        let cwd = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
        let local = location == "local"

        guard !(reuseDb && replaceDb) else {
            throw ValidationError("--reuse-db and --replace-db are mutually exclusive.")
        }
        try await handleExistingDatabase(homeDirectory: home, now: now)

        let active = try EstateOpen.catalog(selecting: nil).active
        if noEncrypt {
            switch EstateOpenPosture.fileState(at: active.databaseURL) {
            case .absent, .empty:
                for line in try Self.recordNoEncryptChoice(estate: active, now: now) {
                    print(line)
                }
            case .plaintext:
                print("Estate encryption: already unencrypted; --no-encrypt has nothing to change.")
            case .ciphertext:
                if Self.estateFileCanBeRead(active.databaseURL) {
                    print("Estate encryption: the existing estate is already ENCRYPTED; --no-encrypt does not decrypt it and was ignored.")
                } else {
                    print("Estate encryption: the existing estate cannot be checked; --no-encrypt was ignored and nothing was changed.")
                }
            }
        } else {
            #if os(macOS)
            let provider: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = {
                try EstateOpenPosture.provideKeyWithOrigin(for: $0)
            }
            #else
            let provider: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = nil
            #endif
            do {
                if let line = try Self.defaultEstatePosture(estate: active, now: now, provideKey: provider) {
                    print(line)
                }
            } catch let mismatch as EstateOpenPosture.PostureMismatch {
                #if canImport(Security)
                let line = RequestedPosture.refusalLine(command: "install", mismatch)
                FileHandle.standardError.write(Data((line + "\n").utf8))
                throw ExitCode.failure
                #else
                throw mismatch
                #endif
            } catch let refusal as EstateCatalogError {
                guard case .unreadableEstateManifest = refusal else { throw refusal }
                FileHandle.standardError.write(Data("mootx01: \(refusal)\n".utf8))
                throw ExitCode.failure
            }
        }

        fflush(stdout)

        // Seed the product settings file (`config.json`) with the computed
        // default stats-store path when the key is absent: the install
        // routine's first step, run here as well so an install that selects no
        // client below still seeds it. Idempotent: the routine's own run later
        // writes nothing (R6). Placed after handleExistingDatabase so a cancelled
        // reinstall does not overwrite an operator path that is already set.
        InstallConvergence.seedSettingsDefaults()

        // Resolve the SOURCE binary (the running executable). We never
        // write this path into a client config — instead we copy it to a
        // stable install location and write THAT path. `Bundle.main.executablePath`
        // is the absolute path the executable was launched by (through a link,
        // the link's path; placeBinary and the payload lookup resolve it
        // themselves); the fallback resolves argv[0] against the current directory.
        let sourcePath = Bundle.main.executablePath
            ?? URL(fileURLWithPath: CommandLine.arguments.first ?? "/usr/local/bin/mootx01")
                .standardizedFileURL.path

        let clients = try AgentPicker.pick(yes: yes, target: target, purpose: .install, homeDirectory: home)
        // An install that selects no client places nothing: it seeds the
        // settings above and returns before the binary and the install
        // routine (documented in INSTALLER_INTERFACE § Install routine).
        guard !clients.isEmpty else {
            print("No clients selected. Run `mootx01 install --target <id>` to install a specific client.")
            return
        }

        // Resolve the global integration depth (§4.4). Order of precedence:
        //   --mode flag (honored in both silent and guided modes)
        //   → --yes default (plugin, no prompt)
        //   → guided depth prompt (after the client picker, before apply)
        //   → default (plugin) when the prompt is non-interactive.
        let requestedDepth: InstallDepth
        if let mode {
            guard let parsed = InstallDepth(modeFlag: mode) else {
                throw ValidationError("--mode must be 'server', 'skills', or 'plugin' (got '\(mode)').")
            }
            requestedDepth = parsed
        } else if yes {
            requestedDepth = .default
        } else {
            requestedDepth = AgentPicker.pickDepth()
        }
        // A plugin can own its own MCP connection and route through the resident
        // daemon. Direct stdio installs therefore stop at the skills ceiling;
        // the client config written below remains the connection owner.
        let depth: InstallDepth = noDaemon && requestedDepth == .plugin ? .skills : requestedDepth
        if noDaemon && requestedDepth == .plugin {
            print("Direct stdio requested: using skills depth instead of a connection-owning plugin.")
        }

        // Place the binary and use its installed absolute path as the config
        // `command`. --no-place skips this step for package-manager installs
        // (Homebrew, apt) where the binary is already on PATH and the package
        // manager owns placement. In that case, client configs point at the
        // running binary's resolved path directly.
        let binaryPath: String
        if noPlace {
            binaryPath = sourcePath
            print("Using binary at \(binaryPath) (--no-place: skipping ~/.mootx01 placement)")
            // Proxy symlink: placeBinary creates mootx01-proxy beside the
            // placed binary. --no-place skips placeBinary, but proxy-bridge
            // clients (Claude Desktop) still need the symlink beside the binary
            // they point at. Create it next to the running binary.
            let proxyURL = URL(fileURLWithPath: sourcePath)
                .deletingLastPathComponent()
                .appendingPathComponent("mootx01-proxy")
            let fm = FileManager.default
            if fm.fileExists(atPath: proxyURL.path) {
                try? fm.removeItem(at: proxyURL)
            }
            try? fm.createSymbolicLink(
                atPath: proxyURL.path,
                withDestinationPath: URL(fileURLWithPath: sourcePath).lastPathComponent)
        } else {
            do {
                binaryPath = try Installer.placeBinary(sourcePath: sourcePath, homeDirectory: home)
                print("Placed binary at \(binaryPath)")
                print("Linked   \(MootPaths.binarySymlinkURL(homeDirectory: home).path)")
            } catch {
                print("Could not place binary: \(error)")
                if let hint = Installer.permissionRepairHint(for: error, homeDirectory: home) {
                    print(hint)
                }
                throw error
            }
        }

        print("\nInstalling mootx01 into \(clients.count) client(s)...")

        var installed: [String] = []
        var skipped: [String] = []

        for client in clients {
            // Gate on installed AND enabled — Claude Code tracks
            // enablement separately (~/.claude/settings.json's
            // enabledPlugins map), and an installed-but-disabled plugin
            // does not own the connection. Codex uses its own signals
            // (enabled in config.toml plus a cached package). Skipping or
            // removing the direct entry in either unowned state would leave
            // the client with nothing. The client-to-plugin table and the
            // per-client check live in PluginDetector.
            if !noDaemon,
               PluginDetector.ownsConnection(clientID: client.id, homeDirectory: home) {
                // The plugin is the preferred connection owner (§1): still
                // place the binary/daemon (done above, unconditionally) but
                // skip writing a competing direct entry, and clean up any
                // direct entry a PRIOR install wrote — only when it is
                // confirmed ours-default (§4).
                do {
                    let outcome = try Installer.dedupeDirectEntry(
                        client: client, homeDirectory: home, workingDirectory: cwd, local: local
                    )
                    switch outcome {
                    case .none:
                        break
                    case .removedOursDefault:
                        print("  ⓘ \(client.displayName): removed a stale direct mootx01 entry — the plugin now owns the connection")
                    case let .retainedForeign(reason, path):
                        print("  ⚠ \(client.displayName): a non-default mootx01 entry at \(path) (\(reason)) was left untouched — inspect it by hand")
                    }
                } catch {
                    print("  ✗ \(client.displayName): could not check for a competing direct entry: \(error)")
                }
                print("  ⓘ MOOTx01 plugin already installed — \(client.displayName) connects through it; skipping direct wiring.")
                // A plugin-owned client counts as installed: its MCP wiring succeeded
                // through the plugin, and the depth pass below filters on `installed`.
                // A plugin-owned connection is where the package must stay freshest,
                // so the client is listed here and still gets its depth pass.
                installed.append(client.displayName)
                continue
            }
            do {
                try Installer.install(
                    client: client,
                    binaryPath: binaryPath,
                    daemonURL: MootPaths.residentEndpointURL,
                    homeDirectory: home,
                    workingDirectory: cwd,
                    local: local,
                    directStdio: noDaemon,
                    vaultOff: vaultOff
                )
                installed.append(client.displayName)
            } catch {
                print("  ✗ \(client.displayName): \(error)")
                skipped.append(client.displayName)
            }
        }

        // Write tool permissions into Claude Code settings.json.
        //
        //   default              → TIERED by verb semantics (PermissionsWriter.classify):
        //                          reads, additive writes and memory edits
        //                          allow, other changes to existing state ask,
        //                          destructive purges deny. migrateTiers moves an
        //                          existing ask entry whose default is now
        //                          allow or deny, never an existing allow or
        //                          deny grant, before mergeTiered adds anything still
        //                          missing; both write BOTH the direct
        //                          (mcp__mootx01__) and plugin
        //                          (mcp__plugin_mootx01_memory__) namespaces
        //                          — a rule under only one matches zero calls
        //                          made through the other Claude Code
        //                          connection.
        //   --grant-permissions  → every tool into allow (explicit opt-in to
        //                          full auto-approval of the high-impact surface).
        //   --no-permissions     → write nothing.
        //
        // Tool names come from the linked server surface (ToolProjection), not
        // a hardcoded table that could drift from it.
        if !noPermissions, clients.contains(where: { $0.id == "claude-code" }) {
            let settingsURL = local
                ? MootPaths.localClaudeSettingsURL(workingDirectory: cwd)
                : MootPaths.globalClaudeSettingsURL(homeDirectory: home)
            let toolNames = ToolProjection.tools().map(\.name)
            do {
                if grantPermissions {
                    try PermissionsWriter.merge(into: settingsURL, toolNames: toolNames)
                    print("  ✓ Granted \(toolNames.count) ARIA tool permissions (allow) in \(settingsURL.path)")
                } else {
                    // Move any ask entry from a prior install whose default is now
                    // allow or deny before adding whatever is
                    // still missing. mergeTiered only adds absent entries, so without
                    // this step a stale ask would survive every repeat install run.
                    let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
                    if moved > 0 {
                        print("  ✓ Re-tiered \(moved) existing ARIA tool permission(s) to the current default")
                    }
                    let added = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
                    if added.allow + added.ask + added.deny > 0 {
                        print("  ✓ Claude Code tool permissions: \(added.allow) allowed (reads, new-content writes and memory edits), \(added.ask) ask (other changes to existing state), \(added.deny) denied (destructive) — edit in \(settingsURL.path)")
                    }
                }
            } catch {
                print("  ✗ Could not write permissions: \(error)")
            }
        }

        // Write MOOT.md instructions file for Claude Code.
        do {
            try Installer.writeMOOTmd(homeDirectory: home, local: local, workingDirectory: cwd)
        } catch {
            // Non-fatal: MOOT.md is advisory.
        }

        print("")
        if !installed.isEmpty {
            print("Installed: \(installed.joined(separator: ", "))")
        }
        if !skipped.isEmpty {
            print("Skipped (errors): \(skipped.joined(separator: ", "))")
        }

        // Integration depth (§4.4): server = MCP only (done above); skills/plugin
        // add the canonical SKILL.md / pre-generated package per client. The
        // depth is a target — each client gets the most it supports, and any
        // plugin→skills fallback is reported (the §4.4 ceiling table). Applied
        // to every client whose MCP wiring succeeded, direct or plugin-owned: a
        // plugin-owned connection is not a reason to skip this pass, since that is
        // where the package must stay freshest.
        if depth != .server {
            print("")
            print("Integration depth: \(depth.rawValue)")
            for client in clients where installed.contains(client.displayName) {
                do {
                    // Thread the vault posture so any command/stdio-shaped
                    // entry in the plugin package (the proxy-bridge fallback
                    // for a host whose schema cannot express HTTP) inherits
                    // MOOTX01_VAULT=0 when --vault-off was passed. HTTP-shaped entries are
                    // untouched — the
                    // resident daemon carries the vault posture in its own
                    // launchd environment (`daemonEnv` above), independent
                    // of this call.
                    let outcome = try client.id == "codex" && depth == .plugin
                        ? CodexPluginInstaller.apply(homeDirectory: home, binaryPath: binaryPath,
                            upgradeOnly: false, vaultOff: vaultOff)
                        : DepthInstaller.apply(
                        clientID: client.id,
                        depth: depth,
                        homeDirectory: home,
                        binaryPath: binaryPath,
                        vaultOff: vaultOff
                    )
                    switch outcome {
                    case .server:
                        // Claude Desktop's "plugin" is a Desktop extension, not
                        // a file-drop payload. At plugin depth, install it
                        // programmatically (same registry writes a .mcpb
                        // double-click makes) so the .pkg wires Desktop with no
                        // manual step. Other MCP-only hosts (continue, kiro)
                        // genuinely have no plugin surface.
                        if client.id == "claude-desktop" {
                            #if os(macOS)
                            if depth == .plugin {
                                do {
                                    let written = try ClaudeDesktopExtension.install(
                                        binaryPath: binaryPath,
                                        version: Mootx01.currentVersion,
                                        homeDirectory: home)
                                    if written.isEmpty {
                                        print("  ⓘ \(client.displayName): MCP server wired (Claude Desktop not detected — skipped extension)")
                                    } else if written.count == 1 {
                                        print("  ✓ \(client.displayName): extension installed → restart Claude Desktop to load it")
                                    } else {
                                        print("  ✓ \(client.displayName): extension installed (main + \(written.count - 1) Parall instance\(written.count == 2 ? "" : "s")) → restart Claude Desktop to load it")
                                    }
                                } catch {
                                    print("  ⚠ \(client.displayName): MCP server wired; extension install failed: \(error)")
                                }
                            } else {
                                print("  ⓘ \(client.displayName): MCP server wired.")
                            }
                            #else
                            print("  ⓘ \(client.displayName): MCP server wired.")
                            #endif
                        } else {
                            print("  ⓘ \(client.displayName): server only (no skill/plugin payload for this client)")
                        }
                    case let .skills(path):
                        print("  ✓ \(client.displayName): skill installed → \(path)")
                    case let .plugin(path):
                        print("  ✓ \(client.displayName): plugin installed → \(path)")
                    case let .pluginFellBackToSkills(path, reason):
                        print("  ✓ \(client.displayName): skill installed (plugin → skills: \(reason)) → \(path)")
                    }
                } catch {
                    print("  ✗ \(client.displayName): depth install failed: \(error)")
                }
            }
        }

        // The install routine `mootx01 upgrade` also runs (`InstallConvergence`):
        // config defaults, the required model packages in the share slot beside
        // the placed binary (copied from the release payload beside the source
        // binary when its copy verifies, else fetched and verified; then the model
        // notices file from a release payload), plugin
        // packages of hosts that already have one (the hosts this install just
        // wired are skipped, whatever depth was asked), and the permission tiers unless
        // --no-permissions. It runs BEFORE the services are registered below,
        // so the daemon starts with the models in place; no restart (the
        // registration starts the agents).
        await InstallConvergence.run(
            InstallConvergence.Options(
                restartAgents: false,
                migratePermissions: !noPermissions,
                // Every host this install wired is left to the choice made here
                // (its depth pass, or no plugin work at server depth).
                skipPluginHosts: Set(clients.filter { installed.contains($0.displayName) }.map(\.id))),
            steps: .production(home: home, binaryURL: URL(fileURLWithPath: binaryPath),
                               payloadDirectories: RequiredModels.payloadModelsDirectories(
                                   besideBinary: URL(fileURLWithPath: sourcePath))))

        // Install + launch the moot-mgr management console as a background
        // launchd LaunchAgent. moot-mgr ships beside mootx01 in the macOS
        // release archive, so its source is the sibling of the running binary.
        // macOS-only: launchd is the service manager and moot-mgr is macOS-only.
        #if os(macOS)
        if !noManager {
            let mgrSource = URL(fileURLWithPath: sourcePath)
                .resolvingSymlinksInPath()
                .deletingLastPathComponent()
                .appendingPathComponent("moot-mgr")
                .path
            let mgrPath: String?
            if noPlace {
                // Package manager owns placement — use the sibling binary
                // directly without copying to ~/.mootx01/bin.
                let fm = FileManager.default
                mgrPath = fm.isExecutableFile(atPath: mgrSource) ? mgrSource : nil
            } else {
                do {
                    mgrPath = try Installer.placeMgrBinary(sourceMgrPath: mgrSource, homeDirectory: home)
                } catch {
                    print("  ✗ Could not place moot-mgr: \(error)")
                    mgrPath = nil
                }
            }
            if let mgrPath {
                switch LaunchAgent.install(mgrBinaryPath: mgrPath, homeDirectory: home) {
                case let .installed(plistPath, dashboardURL):
                    print("")
                    print("  ✓ Management console running in the background (launchd: \(MootPaths.launchAgentLabel))")
                    print("    Dashboard:   \(dashboardURL)")
                    print("    LaunchAgent: \(plistPath)")
                case let .launchctlFailed(message):
                    print("")
                    print("  ✗ Could not start the management console via launchd: \(message)")
                    print("    Start it manually any time with:  moot-mgr serve")
                case .installedDisabled:
                    // install never returns this case (it belongs to the
                    // daemon-bundle flow below); the vocabulary is one enum.
                    break
                case .binaryNotFound:
                    print("")
                    print("  ⓘ Management console binary missing — run `moot-mgr serve` manually.")
                }
            } else {
                print("")
                print("  ⓘ moot-mgr console not found beside mootx01 — skipping the background")
                print("    service. Install via the release (install.sh) or build apps/moot-mgr,")
                print("    then re-run `mootx01 install`.")
            }
        }
        #endif

        // Register the resident mootx01 daemon (HTTP MCP server + autonomic governor +
        // telemetry) as a launchd LaunchAgent so it runs at login and restarts on
        // exit — this is the headless daemon the wired clients connect to over
        // HTTP. The plist env switches `mootx01 serve` into resident mode
        // (MOOTX01_HTTP_PORT=4242). macOS-only (launchd).
        #if os(macOS)
        if !noDaemon {
            // Authenticate and classify an existing provider before
            // making any registration decision. A healthy bundled owner makes
            // this a client-only install; a version mismatch blocks a second
            // provider. Absent or unauthenticated ownership proceeds through
            // the normal Community bundle/legacy selection below.
            let ownerOutcome = ProviderOwnershipProbe().detect(homeDirectory: home)
            if ownerOutcome.requiresClientOnlyInstall {
                print("")
                print("  ✓ Using MOOTx01-App resident provider — MCP clients wired; daemon registration skipped.")
                if case .healthy(_, let preferredKind) = ownerOutcome,
                   let preferredKind {
                    print("    Preferred provider: \(preferredKind.rawValue)")
                }
            } else if ownerOutcome.blocksInstallByVersionMismatch {
                if case .incompatible(let verdict) = ownerOutcome {
                    print("")
                    print("  ✗ Provider version mismatch: \(verdict.rawValue)")
                    print("    A second provider was not started. Resolve the version mismatch and re-run.")
                }
            } else {
                if case .unauthenticated = ownerOutcome {
                    print("")
                    print("  ⚠ A provider is present but could not be authenticated.")
                    print("    Installing normally; the existing process is not stopped.")
                }

            switch BundleSignatureVerifier.production.gate(homeDirectory: home) {
            case .verified:
                // The signed provider bundle is the Community 1.1 production
                // daemon. Remove the legacy raw-serve registration before
                // starting it so two launchd jobs can never race for custody.
                LaunchAgent.uninstallDaemon(homeDirectory: home)
                installDaemonBundleIfPresent(home: home)
            case .unverified:
                // Surface the signature refusal without removing or starting
                // either provider. The verifier runs again inside the helper
                // so one message path owns the bounded diagnostic.
                installDaemonBundleIfPresent(home: home)
            case .absent:
            // MOOTX01_VAULT: "0" = vault-off (--vault-off); "1" = vault-on (default).
            // The flag pair is mutually exclusive by convention: if both are set
            // (CLI parse does not block this) --vault-off wins (safer default).
            // When neither is set, vault is on the default posture.
            let vaultValue = vaultOff ? "0" : "1"
            // MOOTX01_SUBJECT_RIDER: "0" = --subject-rider-off; "1" = on, the default.
            // Availability is still
            // checked at serve; this only records the operator's choice.
            let subjectRiderValue = subjectRiderOff ? "0" : "1"
            // The daemon finds its estate through the catalog in the platform
            // configuration directory, so no data-directory or encryption value
            // travels in the environment: the estate manifest is the one record
            // of the at-rest posture, and a hand-run `mootx01 serve` reads the
            // same catalog and manifest as the launchd daemon.
            // The daemon resolves its stats store from MootPaths.daemonStatsStorePath (R6),
            // the same path moot-mgr reads, so no stats value travels in the environment.
            // MOOTX01_RESIDENCY is written out as the default, "ram"
            // (ram-resident, 25% of physical RAM), so the daemon's residency
            // is set where the process is defined and never implied by an
            // absent key; a later change of default is a diff here, not a
            // silent shift (ADR-030 D4).
            let daemonEnv = [
                "MOOTX01_HTTP_PORT": String(MootPaths.defaultResidentPort),
                "MOOTX01_VAULT": vaultValue,
                "MOOTX01_SUBJECT_RIDER": subjectRiderValue,
                "MOOTX01_RESIDENCY": "ram",
            ]
            switch LaunchAgent.installDaemon(binaryPath: binaryPath, homeDirectory: home, environment: daemonEnv) {
            case let .installed(plistPath, endpointURL):
                print("")
                print("  ✓ Resident mootx01 daemon running in the background (launchd: \(MootPaths.daemonLabel))")
                print("    MCP endpoint: \(endpointURL)")
                print("    LaunchAgent:  \(plistPath)")
            case let .launchctlFailed(message):
                print("")
                print("  ✗ Could not start the resident daemon via launchd: \(message)")
                print("    Start it manually any time with:  mootx01 serve --http 4242")
            case .installedDisabled:
                // installDaemon never returns this case (it belongs to the
                // daemon-bundle flow below); the vocabulary is one enum.
                break
            case .binaryNotFound:
                print("")
                print("  ⓘ mootx01 binary missing — run `mootx01 serve --http 4242` manually.")
            }

            }
            }
        }
        #endif

        // Parall sandboxed app instances — scan for cloned configs and wire each.
        // Parall creates per-instance directories under
        // ~/Library/Application Support/Parall/; each instance that has a
        // supported client installed has the client's config file at the root of
        // its instance directory. We detect and wire all of them using the same
        // entry as the native client install.
        #if os(macOS)
        var parallInstalled: [(client: String, path: String)] = []
        var parallSkipped:   [(client: String, path: String, error: String)] = []

        // Scope: only the clients the user actually selected (--target or the
        // picker). Iterating MCPClients.supported would wire every Parall
        // instance of every client regardless of --target.
        for client in clients {
            // Continue (YAML) has no JSON config to merge — skip it.
            // isHeadlessStdio clients are skipped (none currently, guard for future).
            guard !client.isHeadlessStdio,
                  client.id != "continue"
            else { continue }

            let parallPaths = Installer.parallConfigPaths(client: client, homeDirectory: home)
            for configURL in parallPaths {
                do {
                    // §4.2: same backup discipline as native configs.
                    try Installer.backupExisting(at: configURL)
                    // directStdio/vaultOff must be forwarded here exactly as the
                    // native path forwards them to Installer.install above. Both
                    // default to false, so omitting them would write an
                    // http://127.0.0.1:4242 entry that any same-user process could
                    // bind and impersonate while no daemon is running.
                    try Installer.mergeIntoJSONConfig(
                        at: configURL,
                        client: client,
                        binaryPath: binaryPath,
                        daemonURL: MootPaths.residentEndpointURL,
                        directStdio: noDaemon,
                        vaultOff: vaultOff
                    )
                    parallInstalled.append((client.displayName, configURL.path))
                } catch {
                    parallSkipped.append((client.displayName, configURL.path, "\(error)"))
                }
            }
        }

        if !parallInstalled.isEmpty {
            print("")
            print("Parall sandboxed instances:")
            for (name, path) in parallInstalled {
                // Abbreviate the long path for readability: show Parall/<instance>/filename
                let abbreviated = path.components(separatedBy: "/Parall/").last
                    .map { "Parall/" + $0 } ?? path
                print("  ✓ \(name): \(abbreviated)")
            }
        }
        for (name, path, error) in parallSkipped {
            print("  ✗ \(name) (\(path)): \(error)")
        }
        #endif

        // If ~/.local/bin is not on PATH, the wrapper won't resolve as a
        // bare `mootx01` command — print a PATH advisory. (MCP clients use
        // the absolute config path regardless, so this only affects running
        // `mootx01` by name in a shell.)
        let localBinDir = MootPaths.localBinDirURL(homeDirectory: home).path
        let pathEnv = ProcessInfo.processInfo.environment["PATH"] ?? ""
        let onPath = pathEnv.split(separator: ":").contains { String($0) == localBinDir }
        if !onPath {
            print("")
            print("\(localBinDir) is not on your PATH. Add it:")
            print("  export PATH=\"\(localBinDir):$PATH\"")
        }

        print("")
        print("Run `mootx01 status` to confirm your setup.")

        // Vault posture disclosure, mandatory: tell the user about the Vault
        // surface so they can make an informed security choice. Disclosure
        // is always printed regardless of which Vault flag was passed, so
        // the user knows the current state and how to change it.
        print("")
        if vaultOff {
            print("Vault (import/export to disk) is OFF.")
            print("  To re-enable: mootx01 install --vault-on")
        } else {
            print("Vault (import/export to disk) is ON by default.")
            print("  For a more secure position: mootx01 install --vault-off  # disables import/export")
        }
    }

    // MARK: - daemon bundle (macOS)

    #if os(macOS)
    /// Register and start the enabled daemon provider bundle, then run its
    /// read-only census. Honest skips otherwise:
    /// the census requires the SIGNED provider (only it can observe the
    /// canonical App Group tier), so no bundle means no census — never a
    /// CLI-side imitation of it.
    private func installDaemonBundleIfPresent(home: URL) {
        // Verify the static signature before either registration or census.
        // A planted executable must never become a launchd target, even if a
        // later activation step would otherwise reject it.
        switch BundleSignatureVerifier.production.gate(homeDirectory: home) {
        case .absent:
            print("")
            print("  ⓘ Daemon provider bundle not present — using the legacy resident service.")
            return
        case .unverified(let message):
            print("")
            print("  \(message)")
            print("    Daemon bundle activation skipped until the signature is repaired.")
            return
        case .verified:
            break
        }
        switch LaunchAgent.activateDaemonBundleEnabled(homeDirectory: home) {
        case let .installed(plistPath, endpointURL):
            print("")
            print("  ✓ Community daemon provider registered and started (launchd: \(DaemonBundle.launchAgentLabel))")
            print("    MCP endpoint: \(endpointURL)")
            print("    LaunchAgent: \(plistPath)")
        case let .launchctlFailed(message):
            print("")
            print("  ✗ Could not start the daemon provider bundle: \(message)")
            return
        case .binaryNotFound:
            print("")
            print("  ✗ Daemon provider bundle executable is missing.")
            return
        case .installedDisabled:
            return
        }
        // Read-only census through the signed provider. Classifications and
        // digests only — the provider prints no raw paths.
        let census = DaemonBundle.runReadOnlyMode("census", homeDirectory: home)
        if let output = census.output, census.code == 0 {
            print("  Census (read-only, provider-reported):")
            print("    \(output)")
            if let sentence = censusSentence(output) {
                print("  \(sentence)")
            }
        } else {
            print("  ⓘ Census unavailable (provider exit \(census.code)).")
        }
        // Bootstrap proved registration, not hosting: the provider takes
        // its own census and activates its estate after launchd starts it,
        // and either may decline. Give it a few seconds, then report what
        // it did rather than what launchd did.
        let port = residentProbePort(environment: ProcessInfo.processInfo.environment)
        if ResidentPortProbe.waitUntilListening(port: port, deadlineMs: 5_000) {
            print("  Provider: port \(port) answering (unverified — not proof of readiness)")
        } else {
            print("  ✗ Provider is registered but not hosting.")
            for line in ProviderLastExit.explanationLines(homeDirectory: home) {
                print("  \(line)")
            }
        }
    }

    /// One sentence for the census dispositions that stop the provider from
    /// hosting. The disposition strings are the provider's wire vocabulary
    /// (`EstateDisposition.wireEncoding`); the two named here are the ones a
    /// user has to act on, and the rest need no sentence because the
    /// provider proceeds.
    private func censusSentence(_ censusJSON: String) -> String? {
        guard let data = censusJSON.data(using: .utf8),
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let disposition = object["disposition"] as? String
        else { return nil }
        switch disposition {
        case "multiple-estates-hard-stop":
            return "✗ More than one estate candidate was found and not all of them can be verified; the provider will not host until only one remains."
        case "canonical-unobservable":
            return "✗ The provider could not observe its own estate location, so it will not host; check the bundle signature."
        default:
            return nil
        }
    }
    #endif
}
