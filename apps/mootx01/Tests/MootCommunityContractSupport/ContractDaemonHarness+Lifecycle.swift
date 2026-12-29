// ContractDaemonHarness+Lifecycle.swift
//
// Start the headless daemon and wait for its descriptor; stop it.

import Foundation
import AriaMCP
import MootDaemonProvider
import ServingLib

extension ContractDaemonHarness {

    // ── Lifecycle ─────────────────────────────────────────────────────────────

    /// Start the daemon and block until it publishes its descriptor.
    ///
    /// Returns the parsed `FirstPartyDescriptor` so callers can inspect fields.
    @discardableResult
    func start() throws -> FirstPartyDescriptor {
        try process.run()

        let deadline = Date().addingTimeInterval(Self.descriptorPollTimeout)
        var parsedDescriptor: FirstPartyDescriptor?
        while Date() < deadline {
            if let data = try? Data(contentsOf: descriptorFile),
               let d = DescriptorPublisher.decode(data) {
                parsedDescriptor = d.descriptor
                break
            }
            Thread.sleep(forTimeInterval: Self.descriptorPollInterval)
        }
        guard let d = parsedDescriptor else {
            stop()
            throw HarnessError.descriptorNotFound(waited: Self.descriptorPollTimeout)
        }
        self.descriptor = d
        // The port comes from the descriptor's endpoint; 4242 is the fallback when it has none.
        if let endpointURL = URL(string: d.endpoint), let port = endpointURL.port {
            self.boundPort = port
        } else {
            self.boundPort = 4242
        }
        return d
    }

    /// Send SIGTERM to the daemon and wait for exit.
    /// Exit is read from `isRunning`, not `waitUntilExit`: tests can run this harness on
    /// Swift-concurrency pool threads, where `waitUntilExit` can spin forever waiting on the launching
    /// thread's run loop. 10 ms is a poll interval, not a deadline.
    func stop() {
        guard process.isRunning else { return }
        process.terminate()
        while process.isRunning { usleep(10_000) }
    }
}
