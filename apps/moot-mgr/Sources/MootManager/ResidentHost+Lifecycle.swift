// ResidentHost+Lifecycle.swift
//
// Starting and stopping the host's surfaces.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

extension ResidentHost {
    // MARK: - Lifecycle

    /// Start the host: open the store, bring up the read-API, start its automatic
    /// manager-lane check (S-555), bring up the control channel, and launch the
    /// retention loop. The read-API's `stop()` stops the lane check.
    ///
    /// Port selection (spec §12): an explicitly requested port binds exactly —
    /// busy fails. The built-in default hunts upward from `httpPort` by
    /// retrying the bind on the next candidate (no probe race) up to
    /// `ResidentHostConfig.huntRange` ports. Whatever port binds is written
    /// to the §12 `mgr.port` file when the config names one. `stop()` removes
    /// that file only if this host's write succeeded.
    ///
    /// The estates directory's key is dealt with first, before the manager's store
    /// opens, so a refusal leaves nothing running. The default estate's posture is
    /// resolved here. Encrypted posture loads the key and creates it when nothing is
    /// there (R-36, R-78). Plaintext posture loads only: it creates no key, and a key
    /// that exists but cannot be read stops the start with nothing replaced (R-12).
    ///
    /// - Throws: Any error from the key step, opening the store, or binding the
    ///   surfaces. The key step throws a `StorageError` that names the estates directory.
    public func start() async throws {
        let posture = config.postureSource.resolve()
        try EstateKeyCustody(
            service: config.estateKeyService, directory: config.estatesDirectory, makeStore: keyStore)
            .prepareForStart(posture: posture)
        try await manager.start()

        let candidates: [UInt16] = config.httpPortExplicit
            ? [config.httpPort]
            : (0...ResidentHostConfig.huntRange).map { config.httpPort &+ $0 }
        var startedAPI: HTTPReadAPI?
        var lastError: Error?
        for port in candidates {
            let api = HTTPReadAPI(
                manager: manager,
                port: port,
                controlToken: config.controlToken,
                startInstant: startInstant,
                clock: clock,
                admin: admin,
                maxConnections: config.httpMaxConnections
            )
            do {
                try await api.start()
                if port != config.httpPort {
                    logger.info("port \(self.config.httpPort) busy; hunted to \(port)")
                }
                startedAPI = api
                break
            } catch {
                lastError = error
            }
        }
        guard let api = startedAPI else {
            // candidates is never empty, so lastError is always populated here;
            // notStarted is an unreachable fallback to satisfy the type.
            throw lastError ?? ManagerError.notStarted
        }
        self.httpAPI = api
        await api.startLaneKeepAlive()

        let control = ControlChannel(api: api, socketPath: config.controlSocketPath)
        try await control.start()
        self.control = control
        // (api.start()/control.start() are synchronous throwing actor methods;
        // `await` here is the actor hop, not an async operation.)

        // §12 port file: record the BOUND port for status/dashboard discovery
        // (only when the config names a location — see `portFileURL`).
        if let portFile = config.portFileURL {
            let bound = await api.boundPort()
            try? FileManager.default.createDirectory(
                at: portFile.deletingLastPathComponent(),
                withIntermediateDirectories: true
            )
            do {
                try "\(bound)\n".write(to: portFile, atomically: true, encoding: .utf8)
                wrotePortFile = true
            } catch {
                // A failed write leaves `wrotePortFile` false, so stop() will not
                // touch whatever is at this path.
                logger.warning("cannot write port file \(portFile.path): \(error) (continuing)")
            }
        }

        startRetentionLoop()
        logger.info("ResidentHost started (HTTP :\(self.config.httpPort), UDS \(self.config.controlSocketPath))")
    }

    /// Stop the host: cancel the retention loop, tear down both surfaces, close
    /// the store. Idempotent.
    public func stop() async {
        retentionTask?.cancel()
        retentionTask = nil
        await control?.stop()
        control = nil
        if wrotePortFile, let portFile = config.portFileURL {
            // Remove the §12 port file only when start() wrote it. The removal does
            // not check the file's contents, so a file another instance wrote over
            // this path after our write is removed too.
            try? FileManager.default.removeItem(at: portFile)
            wrotePortFile = false
        }
        await httpAPI?.stop()
        httpAPI = nil
        await manager.stop()
    }
}
