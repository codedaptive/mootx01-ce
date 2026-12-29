#if os(macOS)
import Darwin
import Synchronization

/// Who reports a mootai child's memory, and which process that is. It is
/// readable from any thread and never waits on the `MootAIChild` actor: the
/// actor is held while a stop waits for the child to exit (at most the graceful
/// period plus the reap deadline), and a memory sample must return meanwhile.
///
/// The child is named by an `Identity`: its pid together with the start time the
/// kernel recorded for it. A read validates both, so a pid that has been reused
/// by another process after the child was reaped reads nothing, where the pid
/// alone would report the other process's memory. The kernel reads are in
/// `MootAIMemoryProbe+Kernel.swift`.
///
/// The lock covers only a copy of the owners and identity and their assignment.
/// It is never held across a kernel read, a launch, a stop, a kill or a reap.
final class MootAIMemoryProbe: Sendable {
    /// A process as the kernel identifies it for the life of the process: its
    /// pid and its start time. A pid alone is reused once the process is reaped.
    struct Identity: Sendable, Equatable {
        /// The process id.
        let pid: pid_t
        /// Whole seconds of the start time (`pbi_start_tvsec`).
        let startSeconds: UInt64
        /// Microseconds within that second (`pbi_start_tvusec`).
        let startMicroseconds: UInt64
    }

    /// What the lock guards.
    private struct State {
        /// Owners in registration order; only the first is reported the child's bytes.
        var owners: [String] = []
        /// The running child, or nil.
        var identity: Identity?
    }

    private let state = Mutex(State())

    /// A probe with no owners and no child.
    init() {}

    /// Register `owner` (a package id or a hosted model's name) as one that asks
    /// for the child's memory. An owner already registered keeps its place.
    func addOwner(_ owner: String) {
        state.withLock { if !$0.owners.contains(owner) { $0.owners.append(owner) } }
    }

    /// Stop `owner` asking for the child's memory.
    func removeOwner(_ owner: String) {
        state.withLock { $0.owners.removeAll { $0 == owner } }
    }

    /// Name the running child (nil: none).
    func attach(_ identity: Identity?) {
        state.withLock { $0.identity = identity }
    }

    /// Name no child.
    func detach() {
        state.withLock { $0.identity = nil }
    }

    /// The child's resident bytes for `owner`: reported to the first owner only,
    /// so a sum over owners counts the one process once; nil for every other
    /// owner, while no child is attached, and when the attached child's identity
    /// no longer matches a live process.
    func residentBytes(owner: String) -> Int64? {
        let identity = state.withLock { $0.owners.first == owner ? $0.identity : nil }
        return identity.flatMap(Self.residentBytes(of:))
    }

    /// The child's resident bytes whoever owns them (the child's `health`); nil
    /// while no child is attached or its identity no longer matches a live process.
    func residentBytes() -> Int64? {
        let identity = state.withLock { $0.identity }
        return identity.flatMap(Self.residentBytes(of:))
    }
}
#endif
