// CommunityResidentMain+MakeCommunityDispatch.swift
// The shared composition of the six coordinator families into one CommunityContractDispatch (macOS with Security only).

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
    // MARK: - Shared composition

    /// Construct all six coordinator families and return a fully-wired
    /// CommunityContractDispatch.
    ///
    /// Called by BOTH `runProduction` (production layout + Keychain key provider,
    /// after `DaemonProvider.activate` succeeds) and by the dedicated
    /// `mootx01-daemon-contract-host` binary (temp layout + plaintext key provider,
    /// for headless contract testing). Using one function for both paths means the
    /// harness certifies EXACTLY the coordinator composition that production runs —
    /// any bug in coordinator wiring is caught before it reaches a user machine.
    ///
    /// - Parameters:
    ///   - host: The daemon's estate host over the catalog record. Opened here
    ///     once (Obsidian sync and transfer need the open handle at
    ///     construction); the lifecycle, capture and review coordinators share
    ///     the same open. A transient record (contract tests, proof hosts) is
    ///     plaintext with its identity in memory, so a terminated test host
    ///     leaves no Keychain residue; a registered record (production) is the
    ///     machine's own.
    ///   - layoutURL: The daemon's state directory for the sidecar JSON files.
    ///     In production `<configuration directory>/community-daemon/`; in
    ///     contract tests a temp dir.
    ///   - state: The provider state (instance + estate UUIDs). In production, sourced
    ///     from `ProviderActivation.descriptor`; in contract tests, synthetic UUIDs.
    ///   - obsidianWatcherPollSeconds: Watcher poll interval for `CommunityObsidianCoordinator`.
    ///     Production uses the default (10 s); contract tests pass a large value (600 s)
    ///     to suppress background activity that would interfere with deterministic tests.
    ///   - obsidianEstatePollSeconds: Estate poll interval for obsidian. Same intent.
    ///   - obsidianHealthCheckSeconds: Health-check interval for obsidian. Same intent.
    public static func makeCommunityDispatch(
        host: CommunityEstateHost,
        layoutURL: URL,
        state: CommunityProviderState,
        firstPartyProvider: (any FirstPartyProvider)? = nil,
        obsidianWatcherPollSeconds: Int = 10,
        obsidianEstatePollSeconds: Int = 60,
        obsidianHealthCheckSeconds: Int = 30
    ) async throws -> CommunityContractDispatch {
        // lifecycle + capture + review share the host and the state directory.
        // None of them perform IO at init time; they reach the estate through
        // the host on first tool call.
        let lifecycle = CommunityEstateLifecycleCoordinator(host: host, layoutURL: layoutURL)
        let capture = CommunityCaptureCoordinator(host: host, layoutURL: layoutURL)
        let review = CommunityReviewCoordinator(host: host, layoutURL: layoutURL)
        // obsidian + transfer compose on GeniusLocusKit and need the open handle
        // now: one estate, the same the coordinators above read and write.
        let handle: EstateHandle
        do {
            handle = try await host.handle()
        } catch {
            throw CommunityResidentError.estateOpenFailed(error)
        }
        let kit = host.kit
        // A stable provider may opt into a context resolver for the daemon's
        // current GLK session. The provider keeps its executor and ledgers;
        // this composition root neither creates a ToolDispatcher nor forwards
        // first-party calls through the public MCP surface.
        if let contextConsumer = firstPartyProvider as? any FirstPartyProviderExecutorContextConsumer {
            await contextConsumer.installFirstPartyProviderExecutorContext(
                CommunityFirstPartyProviderExecutorContext(host: host)
            )
        }
        let obsidian = CommunityObsidianCoordinator(
            layoutURL: layoutURL,
            kit: kit,
            handle: handle,
            watcherPollSeconds: obsidianWatcherPollSeconds,
            estatePollSeconds: obsidianEstatePollSeconds,
            healthCheckSeconds: obsidianHealthCheckSeconds
        )
        let transfer = CommunityTransferCoordinator(
            layoutURL: layoutURL,
            kit: kit,
            handle: handle
        )
        // LAN coordinator with no authority: the daemon honestly reports that
        // lan_start requires authority when the daemon is not configured for LAN
        // serving. Both production and contract tests use the no-authority init
        // (LAN authority requires a separate capability grant not wired here).
        let lan = CommunityLANCoordinator(
            layoutURL: layoutURL,
            hasAuthority: false,
            bindAddress: "127.0.0.1",
            lanPort: 0
        )

        return CommunityContractDispatch(
            state: state,
            lifecycle: lifecycle,
            capture: capture,
            review: review,
            obsidian: obsidian,
            transfer: transfer,
            lan: lan
        )
    }
}
#endif
