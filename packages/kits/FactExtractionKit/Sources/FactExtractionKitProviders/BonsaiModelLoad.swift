#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import Foundation
import ModelRuntimeKitProviders

/// Loads a Core AI judge's models once, on the first call that needs them, and
/// hands every later call the same models. A failed load is kept: the
/// activation tried once, and each later call fails at once with the same error
/// rather than compiling the asset again.
actor BonsaiModelLoad<Loaded: Sendable> {
    private let body: @Sendable () async throws -> Loaded
    private var task: Task<Loaded, any Error>?

    init(_ body: @escaping @Sendable () async throws -> Loaded) { self.body = body }

    func value() async throws -> Loaded {
        if let task { return try await task.value }
        let task = Task { try await body() }
        self.task = task
        return try await task.value
    }
}
#endif
