// AriaResident+RunResidentDaemon.swift
//
// One function, `AriaResident.runResidentDaemon`, over the 150-line limit:
// its body is one ordered composition (admission, telemetry, hosts, server,
// the monitoring, metrics and vault tasks, then the serve and the stops) whose
// locals are shared across those steps, so it stays whole here rather than
// being cut by a logic edit.

import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import PersistenceKit
import Synchronization
import VaultKit

extension AriaResident {
    public static func runResidentDaemon(
        dispatcher: ARIA_MCPDispatcher,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        config: ResidentConfig,
        now: Date,
        connectionSecret: String?,
        mounts: [EstateMount] = [],
        serve: (@Sendable ([EstateHostStatus]) async throws -> Void)? = nil,
        mountSkipReporter: (@Sendable (String) -> Void)? = nil
    ) async throws {
        let frozen = dispatcher.tooling.map { $0.posture == .frozen }
        let admission = try admitMounts(mounts, defaultHandle: handle, frozen: frozen)
        for skip in admission.skipped {
            let line = skip.message
            Logging.stderr.log(line)
            if let mountSkipReporter {
                mountSkipReporter(line)
            } else {
                skip.logLine.writeToUnifiedLog()
            }
        }
        // A skipped mount's handle is never stopped or closed here: it is the same
        // estate the default host or an earlier mount's host serves, and that
        // host's stop owns the close (the default's caller, or the mount host's
        // close on stop). Closing it again would close a served estate.
        let admittedMounts = admission.admitted

        let wiring = await installManagerTelemetry(storePath: config.statsStorePath)
        let statsStore = wiring?.store
        let observer = wiring?.observer

        // Topology snapshot wiring: each host's governor writes through closures
        // the host builds over the shared stats store; the HTTP server reads the
        // default estate's snapshot through this reader. AriaMCP never imports
        // ObserverSink.
        let topologyReader: (@Sendable (String?) async -> Data?)? = statsStore.map {
            EstateHost.topologySnapshotReader(store: $0, estate: handle.estateUUID)
        }

        // inject the monitoring control into the dispatcher so
        // moot_monitoring_status can read the stats store and moot_monitoring_set
        // can write it without
        // AriaMcpKit importing ObserverSink. The concrete type lives here because
        // AriaResident is the only module that imports both AriaMCP (for the
        // protocol) and ObserverSink (for StatsStore). In stdio mode and
        // provision-less contexts, statsStore is nil, so monitoringControl is nil
        // and the tool reports "unavailable" — never fabricating state.
        let monitoringControl: (any MonitoringControl)? = statsStore.map { store in
            StatsStoreMonitoringControl(store: store)
        }
        let residentDispatcher: ARIA_MCPDispatcher
        if let monitoringControl, let existingTooling = dispatcher.tooling {
            // Re-wrap the dispatcher with the monitoring seam wired. ToolDispatcher
            // is a value type, so this copies all fields and overwrites only
            // monitoringControl. ARIA_MCPDispatcher.init re-invokes ToolProjection
            // to regenerate the projected-tool list — idempotent and cheap.
            // Community-only mode (tooling == nil) has no monitoring seam; skip.
            let updatedTooling = existingTooling.withMonitoringControl(monitoringControl)
            residentDispatcher = ARIA_MCPDispatcher(info: dispatcher.info, tooling: updatedTooling)
        } else {
            residentDispatcher = dispatcher
        }
        // One host per estate. The duty period is the Signal 14 cadence (at least
        // a second); the fast lane is span encode's own cadence.
        let dutyCadenceSeconds = wholeSeconds(config.factExtractionCadenceSeconds)
        let fastCadenceSeconds = wholeSeconds(SpanEncodeSignal.defaultCadenceSeconds)
        func hostConfig(
            _ ownership: EstateHostOwnership,
            marker: EstatePIDMarker?,
            launchesDerivedAccelerators: Bool,
            connectionSecret: String?
        ) -> EstateHostConfig {
            EstateHostConfig(
                ownership: ownership,
                marker: marker,
                brainTickMs: config.brainTickMs,
                dutyCadenceSeconds: dutyCadenceSeconds,
                fastCadenceSeconds: fastCadenceSeconds,
                launchesDerivedAccelerators: launchesDerivedAccelerators,
                frozen: frozen ?? false,
                launchNow: now,
                connectionSecret: connectionSecret,
                dutyLimits: config.dutyLimits,
                factExtractionCadenceSeconds: config.factExtractionCadenceSeconds,
                factExtractorFactory: config.factExtractorFactory,
                factQualifierFactory: config.factQualifierFactory,
                statsStore: statsStore,
                poolDirectory: config.poolDirectory,
                poolTableArtifactURL: config.poolTableArtifactURL)
        }
        let defaultHost = EstateHost(
            kit: kit, handle: handle,
            config: hostConfig(.caller, marker: nil, launchesDerivedAccelerators: serve == nil,
                               connectionSecret: connectionSecret))
        let mountHosts = admittedMounts.map { mount in
            EstateHost(
                kit: kit, handle: mount.handle,
                config: hostConfig(.host, marker: mount.marker, launchesDerivedAccelerators: true,
                                   connectionSecret: nil))
        }
        let roster = residentRoster(defaultHost: defaultHost, mountHosts: mountHosts)
        let runTransport: @Sendable () async throws -> Void
        if let serve {
            runTransport = { try await serve(roster) }
        } else {
            let server = HTTPServer(
                dispatcher: residentDispatcher, port: config.port, maxBodyBytes: config.maxBodyBytes,
                topologyReader: topologyReader,
                estateHosts: roster)
            let bound = try server.bind()
            runTransport = { await server.serve(withFD: bound.fd) }
        }
        let mountStarts = zip(admittedMounts, mountHosts).map { mount, host in (mount.handle, host) }
        async let starts: Void = {
            for (estate, host) in [(handle, defaultHost)] + mountStarts {
                do {
                    try await host.start()
                } catch {
                    Logging.stderr.log(
                        "AriaResident estate host: estate \(estate.estateUUID.uuidString) did not start: \(redactPostgresSecrets("\(error)", connectionString: connectionSecret))")
                }
            }
        }()

        // Continuous monitoring gate: the observer program re-decides its enable
        // state on each poll from the live store flag (OR the ARIA_MCP_OBSERVER
        // env opt-in), so a moot-mgr on/off flip takes effect without a restart.
        // Only when telemetry is wired; "off is free" preserved. When the gate is
        // on, the observer's bounded recent window count is logged on transition
        // so the operator can confirm samples are flowing (the liveness signal).
        let pollMs = config.monitoringPollMs
        let monitoringTask: Task<Void, Never>? = (statsStore.flatMap { store in observer.map { (store, $0) } }).map { (store, obs) in
            Task {
                let pollNs = UInt64(pollMs) * 1_000_000
                var last: Bool? = nil
                while !Task.isCancelled {
                    do {
                        let storeFlag = try await store.isMonitoringEnabled()
                        let on = Observer.shouldEnable(storeFlag: storeFlag)
                        obs.setEnabled(on)
                        if on != last {
                            Logging.stderr.log("AriaResident monitoring gate: \(on ? "on" : "off") (window: \(obs.window.count)/\(obs.window.capacity), totalReceived: \(obs.window.totalReceived))")
                            last = on
                        }
                    } catch {
                        Logging.stderr.log("AriaResident monitoring-gate refresh failed: \(error)")
                    }
                    do { try await Task.sleep(nanoseconds: pollNs) } catch { break }
                }
            }
        }

        // Periodic server-metrics task: emit process RSS, CPU, RPC count, and
        // connections every 30 seconds when monitoring is on. Only wired when
        // telemetry is active (statsStore non-nil); "off is free" preserved.
        //
        // kernelKind is a label taken from the build architecture (arm64 → "simd";
        // all others → "scalar"), not a report of the kernel the process selected:
        // PortableKernel.kernelForCurrentPlatform() chooses at runtime from an
        // ordered priority list (SUBSTRATEKERNEL_SPEC § 5.3) and may pick a kernel
        // this label does not name. It is kept as an arch label so the resident
        // composition layer does not import SubstrateKernel.
        #if arch(arm64)
        let kernelKind = "simd"
        #else
        let kernelKind = "scalar"
        #endif
        let protoVersion = "2025-11-25"
        let serverMetricsTask: Task<Void, Never>? = statsStore.map { _ in
            Task {
                let intervalNs: UInt64 = 30_000_000_000  // 30 seconds
                while !Task.isCancelled {
                    if Intellectus.isEnabled {
                        let now = Date().timeIntervalSince1970
                        // Each counter is read with its own relaxed load, so the set is
                        // not a transactional snapshot; it is consistent only at the
                        // 30-second sampling granularity.
                        reportServerMetrics(
                            rpcCount: globalRPCCounter.load(ordering: .relaxed),
                            activeConnections: globalInflightCounter.load(ordering: .relaxed),
                            connectionsHWM: globalInflightHighWater.load(ordering: .relaxed),
                            count4xx: global4xxCounter.load(ordering: .relaxed),
                            count5xx: global5xxCounter.load(ordering: .relaxed),
                            shedCount: globalShedCounter.load(ordering: .relaxed),
                            latencyNsTotal: globalLatencyNsTotal.load(ordering: .relaxed),
                            latencyFast: globalLatencyBucketFast.load(ordering: .relaxed),
                            latencyMid: globalLatencyBucketMid.load(ordering: .relaxed),
                            latencySlow: globalLatencyBucketSlow.load(ordering: .relaxed),
                            protoVersion: protoVersion,
                            kernelKind: kernelKind,
                            now: now
                        )
                    }
                    do { try await Task.sleep(nanoseconds: intervalNs) } catch { break }
                }
            }
        }

        // Continuous vault resident mode: if MOOTX01_VAULT_PATH is set,
        // start a VaultResidentService alongside the HTTP daemon. The service runs
        // its own internal poll loops (vault→estate via VaultWatcher, estate→vault
        // on the configurable estate-poll interval). Path is canonicalized at
        // parse time (AriaResident.vaultPath) so symlink traversal at the vault
        // root is detected at startup.
        // Privacy fence: only .public_ drawers ever cross to the vault (enforced in
        // VaultBridge.export via VaultExportScope.exportable — NOT configurable here).
        let vaultResidentTask: Task<Void, Never>? = config.vaultPath.map { canonicalPath in
            Task {
                let vaultURL = URL(fileURLWithPath: canonicalPath)
                do {
                    let svc = VaultResidentService(
                        kit: kit,
                        handle: handle,
                        vaultURL: vaultURL,
                        estatePollSeconds: config.vaultEstatePollSeconds,
                        now: { Date() }
                    )
                    try await svc.start()
                    Logging.stderr.log("AriaResident vault resident: started (vault: \(canonicalPath), estatePollS: \(config.vaultEstatePollSeconds))")
                    // Park until cancelled — the service runs its own internal loops.
                    while !Task.isCancelled {
                        do { try await Task.sleep(nanoseconds: 60_000_000_000) } catch { break }
                    }
                    await svc.stop()
                    Logging.stderr.log("AriaResident vault resident: stopped")
                } catch {
                    Logging.stderr.log("AriaResident vault resident: start failed (vault: \(canonicalPath)): \(redactPostgresSecrets("\(error)", connectionString: connectionSecret))")
                }
            }
        }

        var serveFailure: Error?
        do {
            try await runTransport()
        } catch {
            serveFailure = error
        }
        await starts
        monitoringTask?.cancel()
        serverMetricsTask?.cancel()
        vaultResidentTask?.cancel()
        await monitoringTask?.value
        await serverMetricsTask?.value
        await vaultResidentTask?.value
        await stopHosts(mounts: mountHosts, default: defaultHost)
        if let serveFailure { throw serveFailure }
    }
}
