#if os(macOS)
import Foundation

/// One package's runtime backend in the mootai child (`MootAIChild.backend`):
/// `classify` for the classifiers, `generate` for LLMLingua (a package's own
/// backend in the child refuses the task it does not serve). `cancel` does
/// nothing: a request in the child runs to its deadline-bounded answer and the
/// manager reports it cancelled, because killing the child would drop every
/// model in it.
public struct MootAIBackend: ModelRuntimeBackend {
    /// The package this backend runs.
    public let packageID: String
    private let child: MootAIModelChild

    init(child: MootAIModelChild, packageID: String) {
        self.child = child; self.packageID = packageID
    }

    /// Classify `request` in the child.
    ///
    /// - Throws: `ModelEngineRefusal` when the engine refused the model
    ///   (`MootAIChild.checkedRun`); `RuntimeFailure.unavailableBackend` for
    ///   `MootAIFailure.previousChildNotExited` (the previous child is unreaped,
    ///   so the work stays queued: the runtime manager would otherwise count a
    ///   foreign error as a failed inference); otherwise as `MootAIChild.classify`.
    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        // This entry must be observable before the actor hop: an actor-isolated
        // counter cannot advance while a synchronous stop holds it (a graceful
        // exit, then the bounded reap of a kill).
        child.recordClassificationArrival()
        do {
            return try await child.classify(packageID: packageID, request)
        } catch MootAIFailure.previousChildNotExited {
            throw RuntimeFailure.unavailableBackend
        }
    }

    /// Generate `request` in the child.
    ///
    /// - Throws: as `classify`.
    public func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        do {
            return try await child.generate(packageID: packageID, request)
        } catch MootAIFailure.previousChildNotExited {
            throw RuntimeFailure.unavailableBackend
        }
    }

    /// Nothing: see the type's note.
    public func cancel(requestID: UUID) async {}

    /// The child's memory, reported by one backend only (`MootAIChild.residentBytes`).
    /// The read does not wait on the child's actor, so a stop in progress (or a
    /// killed child still being reaped) does not delay it.
    public func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: child.residentBytes(owner: packageID), sampledAt: now)
    }

    /// Unload the package in the child.
    public func unload() async { await child.unload(packageID: packageID) }
}
#endif
