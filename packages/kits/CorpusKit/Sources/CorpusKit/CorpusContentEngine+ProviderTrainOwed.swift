// CorpusContentEngine+ProviderTrainOwed.swift
//
// Whether a provider train is owed (`providerTrainOwed`), read from the
// provider-train stream of the engine's queue
// (tests: Tests/Integration/CorpusKitIntegrationTests/ProviderTrainOwedTests.swift).

import QueueKit

extension CorpusContentEngine {
    /// Whether a provider train is owed: true while a provider-train job, for
    /// any provider configuration, is pending or claimed on the engine's queue.
    /// It claims nothing, and it reads the queue only, never the provider
    /// attestation. A queue that cannot be opened or read throws; that failure
    /// is never answered as false. A stored job row that does not decode is not
    /// counted: the drain retires such a row instead of running it.
    public func providerTrainOwed() async throws -> Bool {
        let queue = try await contentQueue(forTraining: true)
        // CORPUSKIT_SPEC I-21: the owed read runs only over the PersistenceKit backend, where an
        // empty liveJobs means nothing owed (on any other backend it means "cannot list").
        // contentQueue builds a PersistenceKitBackend on every path, and the mounted ingestQueue
        // it returns is one contentQueue built, so no other backend reaches this read.
        return try await !queue.liveJobs(stream: CorpusProviderTrainDuty.stream).isEmpty
    }
}
