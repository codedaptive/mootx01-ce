// CommunityResidentMain+runProduction.swift
// One function of 246 lines, kept whole under the small-files conversion's no-logic-change rule.
// The production resident loop body (macOS with Security only): steps 1 to 6 of the ordering in CommunityResidentMain.swift.

import Foundation
import AriaResident
import AriaMCP
import MootDaemonProvider
import MootProductIdentity
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
#if canImport(Security)
import Security
#endif

#if canImport(Security)
extension CommunityResidentMain {
    /// The production resident loop body (Darwin/macOS only).
    static func runProduction(
        additionalCapabilities: [String],
        firstPartyToolHost: (any FirstPartyToolHost)?,
        firstPartyProvider: (any FirstPartyProvider)?,
        applicationServiceFactory: (@Sendable (CommunityEstateHost, URL) async throws -> any FirstPartyApplicationService)?
    ) async -> (code: Int32, output: String) {
        let now = Date()
        // ── Step 1: pre-bind the TCP socket ──────────────────────────────────
        // A minimal HTTPServer (no dispatcher involvement, no firstPartyAuth)
        // is constructed solely to call bind and reserve port 4242.
        // The returned fd is passed to serve(withFD:) on the real server after
        // activation. This avoids the TOCTOU gap: the descriptor names port 4242
        // BECAUSE we already hold it, not because we hope to bind it later.
        //
        // The minimal dispatcher cannot serve any real request — it has a
        // community-only init with a stub handler that owns no tools. This is
        // intentional: no request is accepted until serve(withFD:) is called on
        // the real server (which happens after activation in step 6). The minimal
        // server is never told to serve; its only purpose is the bind call.
        let preBinder = HTTPServer(
            dispatcher: ARIA_MCPDispatcher(
                info: ARIA_MCPDispatcher.ServerInfo(
                    name: "mootx01-pre-bind",
                    version: "0.0.0"
                ),
                communityHandler: NoOpCommunityHandler()
            ),
            port: 4242,
            firstPartyAuth: nil
        )
        let preBound: (fd: Int32, port: UInt16)
        do {
            preBound = try preBinder.bind()
        } catch {
            let out = encodedFailure("pre-bind-failed: \(error)")
            return (DaemonShellMain.ExitCode.failure.rawValue, out)
        }

        // ── Step 2: build production authorities ─────────────────────────────
        let instanceID = UUID()
        // DataProtectionKeychainAuthority: the production KeychainItemAuthority
        // conformer (MootDaemonProvider). Conforms to ProductionCredentialAuthority
        // so the proof-context refusal fires for any non-nil proofContext.
        // This is NOT the Keychain root the first-party auth server is built on:
        // that DataProtectionKeychainRootProvider is constructed below (step 4)
        // after activation, using the eligibility-derived access group.
        let keychainAuthority = DataProtectionKeychainAuthority()
        // The daemon's estate is the catalog's active record, opened once through
        // GeniusLocusKit by this host; the provider's activate opens it for the
        // readiness proof and every coordinator below shares the same open.
        let estate: CommunityEstateHost
        do {
            estate = try buildEstateHost()
        } catch {
            let out = encodedFailure("estate-host-init-failed: \(error)")
            return (DaemonShellMain.ExitCode.failure.rawValue, out)
        }
        let bind = ProductionBind(reservedFD: preBound.fd, reservedPort: preBound.port)
        let sessions = ProductionSessions()

        // ── Step 3: activate ─────────────────────────────────────────────────
        let provider = DaemonProvider(
            configuration: DaemonProviderConfiguration(
                instanceIdentifier: instanceID,
                binaryVersion: Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "1.1.0",
                capabilities: Array(Set([
                    DescriptorPublisher.authenticatedFirstPartyCapability,
                    "resident-estate",
                    "tool-surface",
                ] + additionalCapabilities)).sorted(),
                proofContext: nil  // nil = production credential custody
            ),
            readback: SecCodeEntitlementReadback(),
            resolver: AppGroupRootResolver(),
            keychain: keychainAuthority,
            estate: estate,
            bind: bind,
            sessions: sessions,
            clock: { UInt64(Date().timeIntervalSince1970) },
            randomBytes: ProductionRandomness.secRandomBytes
        )
        let activation: ProviderActivation
        do {
            activation = try await provider.activate()
        } catch DaemonProviderError.ineligible(let reason) {
            let out = encodedFailure("ineligible: \(reason.rawValue)")
            return (DaemonShellMain.ExitCode.ineligible.rawValue, out)
        } catch DaemonProviderError.lockUnavailable {
            let out = encodedFailure("lock-unavailable")
            return (DaemonShellMain.ExitCode.lockLost.rawValue, out)
        } catch {
            let out = encodedFailure("activation-failed: \(error)")
            return (DaemonShellMain.ExitCode.failure.rawValue, out)
        }

        // Product tools are process infrastructure, so startup belongs to the
        // resident daemon after provider activation and before the HTTP server
        // begins accepting requests. A listener failure tears the provider down
        // and fails startup; the daemon never advertises partial readiness.
        if let firstPartyToolHost {
            do {
                try await firstPartyToolHost.start()
            } catch {
                _ = try? await provider.shutdown()
                let out = encodedFailure("first-party-tool-host-start-failed: \(error)")
                return (DaemonShellMain.ExitCode.failure.rawValue, out)
            }
        }

        // ── Step 4: build real dispatcher + auth server ─────────────────────
        let providerState = CommunityProviderState(
            instanceIdentifier: activation.descriptor.instanceIdentifier,
            estateIdentifier: activation.descriptor.estateIdentifier
        )

        // Build all six coordinator families via the shared composition function.
        // The same function is called by mootx01-daemon-contract-host so the
        // harness certifies the composition production runs.
        // The daemon's own state (sidecar JSON files) lives beside the catalog,
        // in the configuration directory, as moot-mgr's stats store does.
        let productionLayoutURL = Self.daemonStateDirectory
        do {
            try FileManager.default.createDirectory(at: productionLayoutURL, withIntermediateDirectories: true)
        } catch {
            let out = encodedFailure("daemon-state-directory-unavailable: \(error)")
            return (DaemonShellMain.ExitCode.failure.rawValue, out)
        }
        let communityDispatch: CommunityContractDispatch
        do {
            communityDispatch = try await CommunityResidentMain.makeCommunityDispatch(
                host: estate,
                layoutURL: productionLayoutURL,
                state: providerState,
                firstPartyProvider: firstPartyProvider
            )
        } catch {
            await firstPartyToolHost?.stop()
            _ = try? await provider.shutdown()
            let out = encodedFailure("coordinator-init-failed: \(error)")
            return (DaemonShellMain.ExitCode.failure.rawValue, out)
        }

        // No Community recall authority is passed: the dispatcher's default
        // reads the live sensitivity unlock grant in its own ledger, the one
        // `mootx01 unlock` writes through POST /api/control/unlock on this
        // server and `mootx01 lock` clears. The owner's verified session
        // reviews up to the grant and back at .elevated when it expires; a
        // restricted LAN session stays exportable-only at .elevated. Stable
        // provider calls keep the no-grant default (the grant does not reach
        // them).
        let dispatcher = ARIA_MCPDispatcher(
            info: ARIA_MCPDispatcher.ServerInfo(
                name: dispatcherServerName,
                version: activation.descriptor.binaryVersion
            ),
            communityHandler: communityDispatch,
            firstPartyHandler: firstPartyToolHost,
            firstPartyProvider: firstPartyProvider
        )
        // DataProtectionKeychainRootProvider: the Keychain root the auth server is
        // built on, through FirstPartyAuthServer's keychainRoot: entry. Requires
        // the fully expanded Keychain access group (team prefix already applied),
        // which is available from eligibility.expandedKeychainGroup after
        // activation. The group is runtime-read from the signed entitlements —
        // never a compiled-in literal.
        let rootProvider = DataProtectionKeychainRootProvider(
            accessGroup: activation.eligibility.expandedKeychainGroup
        )
        let authServer = FirstPartyAuthServer(
            keychainRoot: rootProvider,
            descriptor: activation.descriptor,
            serverName: dispatcherServerName,
            now: { UInt64(Date().timeIntervalSince1970) },
            randomBytes: ProductionRandomness.secRandomBytes
        )
        // The manager lane's password gate. Its verifier lives in the daemon state
        // directory; the 4242 first-party lane opens its setup windows.
        let managerLaneGate = ManagerLaneGate(
            store: FileManagerLaneVerifierStore(directory: Self.daemonStateDirectory),
            randomBytes: ProductionRandomness.secRandomBytes
        )
        let applicationService: (any FirstPartyApplicationService)?
        do {
            applicationService = try await applicationServiceFactory?(estate, EstateCatalog.configurationDirectory)
        } catch {
            await firstPartyToolHost?.stop()
            _ = try? await provider.shutdown()
            return (DaemonShellMain.ExitCode.failure.rawValue, encodedFailure("application-service-configuration-invalid"))
        }
        // The authenticated transport, the manager lane and background work
        // share one estate, one governor and one lifetime. The manager lane is
        // the one secondary listener; residentServe opens and stops it.
        let runtimeConfig: AriaResident.ResidentConfig
        let runtimeHandle: EstateHandle
        do {
            guard let executable = Bundle.main.executableURL else {
                throw CommunityDaemonError.estateAbsent(estate.record.databaseURL)
            }
            runtimeHandle = try await estate.handle()
            runtimeConfig = try await modelRuntimeConfiguration(host: estate,
                settingsDirectory: EstateCatalog.configurationDirectory,
                executableURL: executable)
        } catch {
            await applicationService?.shutdown()
            await firstPartyToolHost?.stop()
            _ = try? await provider.shutdown()
            return (DaemonShellMain.ExitCode.failure.rawValue, encodedFailure("model-runtime-configuration-failed: \(error)"))
        }

        // ── Step 5: runner Task and SIGTERM handler ───────────────────────────
        // The runner starts the estate hosts, then calls the serve closure with
        // the host roster. residentServe's closure installs the gate liveness
        // exit (S-617 item 2, S-628) before it serves, then builds the
        // HTTPServer over that roster, so the first-party hosted-estates method
        // answers the hosts the runner actually started.
        let connectionSecret: String? = if case .postgresql(let s) = estate.record.backend { s } else { nil }
        let shutdownTask = Task {
            try await AriaResident.runResidentDaemon(dispatcher: dispatcher,
                kit: estate.kit, handle: runtimeHandle, config: runtimeConfig,
                now: now, connectionSecret: connectionSecret,
                serve: CommunityResidentMain.residentServe(
                    dispatcher: dispatcher, port: 4242, firstPartyAuth: authServer,
                    applicationService: applicationService, estateKit: estate.kit,
                    listenFD: preBound.fd, managerLaneGate: managerLaneGate))
        }
        signal(SIGTERM, SIG_IGN)
        let sigSource = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
        sigSource.setEventHandler { shutdownTask.cancel() }
        sigSource.resume()

        // ── Step 6: wait for shutdown ─────────────────────────────────────────
        let runtimeResult = await shutdownTask.result
        await applicationService?.shutdown()
        await firstPartyToolHost?.stop()
        _ = try? await provider.shutdown()

        if case .failure(let error) = runtimeResult {
            return (DaemonShellMain.ExitCode.failure.rawValue, encodedFailure("model-runtime-failed: \(error)"))
        }
        let result: [String: Any] = [
            "mode": "resident",
            "moduleDigest": ProviderSelfReport.moduleDigest(),
            "outcome": "clean-shutdown",
        ]
        let encoded = (try? JSONSerialization.data(
            withJSONObject: result, options: [.sortedKeys]
        )) ?? Data()
        return (DaemonShellMain.ExitCode.success.rawValue, String(decoding: encoded, as: UTF8.self))
    }
}
#endif
