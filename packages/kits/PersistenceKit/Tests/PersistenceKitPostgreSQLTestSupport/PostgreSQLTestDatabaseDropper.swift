// PostgreSQLTestDatabaseDropper.swift

import Darwin
import Foundation

/// Owns names and base URLs only: every operation opens and closes its own
/// admin connection, so no connection can outlive its cleanup task.
actor PostgreSQLTestDatabaseDropper {
    static let shared = PostgreSQLTestDatabaseDropper()

    private var swept = false
    private var queue: [(name: String, base: String)] = []
    private var inFlight = 0

    func sweepOnFirstCreate(base: String) {
        guard !swept else { return }
        swept = true
        Task { await sweep(base: base) }
    }

    func enqueueDrop(name: String, base: String) {
        queue.append((name, base))
        startPendingDrops()
    }

    private func startPendingDrops() {
        // A high cap lets DROPs share forced checkpoints while bounding
        // simultaneous admin connections. A narrow cap serializes checkpoints.
        while inFlight < 32, !queue.isEmpty {
            let database = queue.removeFirst()
            inFlight += 1
            // Case cancellation must not cancel background cleanup.
            Task {
                await PostgreSQLTestDatabase.drop(name: database.name, base: database.base)
                inFlight -= 1
                startPendingDrops()
            }
        }
    }

    private func sweep(base: String) async {
        do {
            for name in try await PostgreSQLTestDatabase.strings(
                "SELECT datname::text FROM pg_database WHERE datname ~ '^moot_test_[0-9]+_[0-9A-Fa-f]+$'",
                in: base
            ) {
                guard let pid = pid_t(name.split(separator: "_")[2]),
                      pid > 0, pid != getpid(),
                      kill(pid, 0) == -1, errno == ESRCH else { continue }
                enqueueDrop(name: name, base: base)
            }
        } catch {
            print("PostgreSQLTestDatabase: could not sweep: \(String(reflecting: error))")
        }
    }
}
