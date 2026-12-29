import Foundation
import ObserverSink

// MARK: - Entry

/// The serve loop: load config, start + handshake both backends, run the bridge
/// until the client disconnects, then flush final stats and tear down. The teardown
/// also runs when the run throws, so the monitoring flag is off and the store is closed
/// on every exit after the store opens.
func runBridge(_ args: [String]) async throws {
    let configPath = try requireOption("--config", in: args)
    let config = try BridgeConfig.load(from: URL(fileURLWithPath: configPath))
    // Validated before any backend starts, so a refused value leaves no process behind.
    let reportInterval = try reportIntervalNanoseconds(optionValue("--report-interval", in: args))

    // backends[0] = backendA, backends[1] = backendB; primaryIndex picks whichever
    // `config.primary` names.
    let backendA = try await startBackend(config.backendA)
    let backendB: BridgeBackend
    do {
        backendB = try await startBackend(config.backendB)
    } catch {
        // backendA is already running. Stop it, so a failed start leaves no process behind.
        await backendA.transport.stop()
        throw error
    }
    let backends = [backendA, backendB]
    let primaryIndex = (config.primary == config.backendA.name) ? 0 : 1

    let stats = BridgeStats()

    let emitted = EmittedSampleCounter()

    // The store is opened only when --stats-store is given; nil means no emission. It is
    // assigned as soon as it opens, so the teardown below finds it after any later failure.
    var statsStore: StatsStore?
    // Rows the store already holds for this dropbox before the run emits anything. The final
    // drain waits for the baseline plus the rows this run adds.
    var baselineRows = 0
    var flushTask: Task<Void, Never>?
    // The run's own error, held so the teardown runs before it is rethrown. Swift has no async
    // defer, so the run is wrapped in do/catch and the teardown below always executes.
    var runError: Error?
    do {
        if let statsStorePath = optionValue("--stats-store", in: args) {
            let store = try await installStatsStore(at: statsStorePath)
            statsStore = store
            baselineRows = try await rowCount(in: store)
        }

        // Periodic flush of the standing stats to the store + stderr, so a long-lived
        // bridge reports over time without the client disconnecting. stderr only —
        // never stdout (the client's JSON-RPC channel).
        let flushStore = statsStore
        flushTask = Task {
            while !Task.isCancelled {
                try? await Task.sleep(nanoseconds: reportInterval)
                if Task.isCancelled { break }
                let snap = await stats.snapshot()
                if flushStore != nil {
                    await emitted.add(emitBridgeSnapshot(snap, now: Date().timeIntervalSince1970))
                }
                FileHandle.standardError.write(Data(snap.rendered(title: "[bridge] rolling stats").utf8))
            }
        }

        let server = BridgeServer(backends: backends, primaryIndex: primaryIndex, stats: stats)

        // Announce readiness on stderr so an operator/harness knows the bridge is up.
        FileHandle.standardError.write(Data(
            "[bridge] ready: backends [\(backendA.name), \(backendB.name)], primary=\(config.primary)\n".utf8))

        try await server.run(clientIn: FileHandle.standardInput,
                             clientOut: FileHandle.standardOutput)
    } catch {
        runError = error
    }

    flushTask?.cancel()
    // Waiting for the flush task to leave its loop keeps a tick from emitting after the count below.
    if let flushTask { await flushTask.value }
    let finalSnap = await stats.snapshot()
    var monitoringError: Error?
    if let statsStore {
        await emitted.add(emitBridgeSnapshot(finalSnap, now: Date().timeIntervalSince1970))
        let total = await emitted.count
        await drainStatsSink(store: statsStore, expectedRows: baselineRows + total)
        // The flag goes off after the drain and before close. PersistenceStatsSink reads the
        // flag before each insert, so a sample emitted after this point is discarded.
        do {
            try await statsStore.setMonitoringEnabled(false)
        } catch {
            monitoringError = error
        }
        await statsStore.close()
    }
    FileHandle.standardError.write(Data(finalSnap.rendered(title: "[bridge] final stats").utf8))
    await backendA.transport.stop()
    await backendB.transport.stop()
    if let runError { throw runError }
    if let monitoringError { throw monitoringError }
}
