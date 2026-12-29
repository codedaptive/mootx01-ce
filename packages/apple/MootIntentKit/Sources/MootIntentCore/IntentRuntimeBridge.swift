import Foundation

// MARK: - IntentRuntimeBridge
//
// The shared runtime for callers the host does not construct (entry points the
// platform instantiates on its own). The host app wires it during synchronous
// app initialization. With no caller or provider registered, the lookup throws
// `IntentRuntimeError.noBridgeRegistered`: it fails closed rather than
// substituting an in-memory implementation.
//
// Usage:
//   1. During app initialization, register a lazy provider that opens the
//      process's durable bridge, or register an already-open caller.
//   2. Entry points that were not handed a caller call
//      IntentRuntimeBridge.shared.bridge() and get back whatever the host
//      registered, or an error if nothing was registered yet.
//
// Registration is synchronous and lock-protected so a cold platform launch cannot
// race an unstructured bootstrap Task. Provider execution remains async.

/// The process-wide fallback bridge for callers the host does not construct.
public final class IntentRuntimeBridge: @unchecked Sendable {

    /// The shared instance. Every caller that resolves via the fallback path
    /// uses this.
    public static let shared = IntentRuntimeBridge()

    public typealias Provider = @Sendable () async throws -> any MootToolCalling

    private let lock = NSLock()
    private var registeredCaller: (any MootToolCalling)?
    private var registeredProvider: Provider?
    /// The provider run in flight, if any. A run starts only while no caller is
    /// registered and no run is in flight. It is cleared when the run completes,
    /// whether it stored a caller or failed, and when `invalidate` drops the caller.
    private var providerTask: (id: UUID, task: Task<any MootToolCalling, any Error>)?

    /// What the single critical section in `bridge()` decided.
    private enum Claim {
        /// A caller is already registered. No provider run is needed.
        case registered(any MootToolCalling)
        /// A provider run is in flight. This caller either started it or joined it.
        case pending(id: UUID, task: Task<any MootToolCalling, any Error>)
    }

    public init() {}

    /// Register the bridge the host opened. Call once at app launch. Calling
    /// again after the first registration is a no-op (first wins).
    public func register(_ caller: any MootToolCalling) {
        lock.withLock {
            guard registeredCaller == nil else { return }
            registeredCaller = caller
        }
    }

    /// Register the cold-start provider. The first provider wins.
    public func registerProvider(_ provider: @escaping Provider) {
        lock.withLock {
            guard registeredProvider == nil else { return }
            registeredProvider = provider
        }
    }

    /// Drop a failed registered caller while retaining the lazy provider that
    /// can re-admit it. Identity protects a replacement from a late failure
    /// reported by an older caller.
    public func invalidate(_ caller: any MootToolCalling) {
        lock.withLock {
            guard let registeredCaller,
                  registeredCaller as AnyObject === caller as AnyObject else { return }
            self.registeredCaller = nil
            providerTask = nil
        }
    }

    /// Return the registered caller, creating it from the lazy provider when none
    /// is registered. Concurrent callers join the one in-flight run. A caller that
    /// arrives after registration gets that caller without a run. A successful run
    /// stores its caller unless one was registered meanwhile, so no further run
    /// starts until `invalidate` drops the caller. A failed run clears the
    /// in-flight task and rethrows, so the next call retries the provider. Throws
    /// `IntentRuntimeError.noBridgeRegistered` when neither a caller nor a provider
    /// exists.
    public func bridge() async throws -> any MootToolCalling {
        // The registered-caller check, the provider lookup and the claim on
        // providerTask all happen in one critical section. Checking the caller in
        // one acquisition and claiming in a later one left a window: a caller that
        // read "no caller", then claimed after the first run had stored its caller
        // and cleared providerTask, started a second provider run.
        let claim = try lock.withLock { () throws -> Claim in
            if let registeredCaller { return .registered(registeredCaller) }
            if let providerTask {
                return .pending(id: providerTask.id, task: providerTask.task)
            }
            guard let provider = registeredProvider else {
                throw IntentRuntimeError.noBridgeRegistered
            }
            let id = UUID()
            let task = Task { try await provider() }
            providerTask = (id, task)
            return .pending(id: id, task: task)
        }
        let inFlight: (id: UUID, task: Task<any MootToolCalling, any Error>)
        switch claim {
        case .registered(let caller):
            return caller
        case .pending(let id, let task):
            inFlight = (id, task)
        }
        do {
            let created = try await inFlight.task.value
            return lock.withLock {
                if providerTask?.id == inFlight.id { providerTask = nil }
                if let caller = registeredCaller { return caller }
                registeredCaller = created
                return created
            }
        } catch {
            lock.withLock {
                if providerTask?.id == inFlight.id { providerTask = nil }
            }
            throw error
        }
    }
}

// MARK: - IntentRuntimeError

public enum IntentRuntimeError: Error, CustomStringConvertible {
    /// The host app did not install its durable provider during initialization.
    /// No in-memory fallback is registered automatically.
    case noBridgeRegistered

    public var description: String {
        "IntentRuntimeBridge: no MootToolCalling bridge registered. "
            + "Register a caller or durable provider during app initialization."
    }
}
