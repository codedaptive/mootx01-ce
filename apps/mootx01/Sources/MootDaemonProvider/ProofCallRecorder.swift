import Foundation

// MARK: - Proof-mode fakes (shell only, journaling, never production)

/// A lock-guarded event counter for the proof shell's fakes.
final class ProofCallRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var events: [String] = []

    func record(_ event: String) {
        lock.lock()
        defer { lock.unlock() }
        events.append(event)
    }

    func count(prefix: String) -> Int {
        lock.lock()
        defer { lock.unlock() }
        return events.filter { $0.hasPrefix(prefix) }.count
    }
}
