import EstateEncryption
import Foundation

private typealias Migrator = EstateEncryptionMigrator

/// A daemon seam that records each call it receives, in order. `isRunning` answers with the
/// `running` value it was built with, and `stop` and `start` answer true. Closures are
/// `@Sendable`, so the recorder guards its list with a lock.
public final class DaemonRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var calls: [String] = []
    private let running: Bool

    public init(running: Bool) {
        self.running = running
    }

    /// Every call so far, in order. An empty list means the daemon was never queried or touched.
    public var recordedCalls: [String] {
        lock.withLock { calls }
    }

    /// The seam to hand to `migrate`.
    public var control: EstateEncryptionMigrator.DaemonControl {
        Migrator.DaemonControl(
            isRunning: {
                self.record("isRunning")
                return self.running
            },
            stop: {
                self.record("stop")
                return true
            },
            start: {
                self.record("start")
                return true
            })
    }

    private func record(_ name: String) {
        lock.withLock { calls.append(name) }
    }
}
