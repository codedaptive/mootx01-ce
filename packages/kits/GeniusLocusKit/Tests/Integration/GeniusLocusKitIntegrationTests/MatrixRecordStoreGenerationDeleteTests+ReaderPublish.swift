import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MatrixRecordStoreGenerationDeleteTests: a reader racing a publish, through a row store that fires a
// hook after the first matrix_cells page (the hooked storage is in the suite's Support file).

extension MatrixRecordStoreGenerationDeleteTests {
    @Test func readerOpenedBeforePublishGetsTruncatedError() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let writer = MatrixRecordStore(storage: storage), estate = UUID()
        try await writer.prepare()
        try await writer.stage(estateID: estate, tier: largeTier(), generation: "gen1", now: matrixTestDate)
        try await writer.publish(estateID: estate, generation: "gen1", expected: nil)
        try await writer.stage(estateID: estate, tier: smallTier(), generation: "gen2", now: matrixTestDate)
        let hook = FirstPageHook { try await writer.publish(estateID: estate, generation: "gen2", expected: "gen1") }
        let reader = MatrixRecordStore(storage: HookedStorage(inner: storage, hook: hook))
        do {
            _ = try await reader.loadGeneration(estateID: estate, generation: "gen1")
            #expect(Bool(false), "Expected truncated matrix generation error")
        } catch let error as MatrixRecordError {
            #expect(error == .corrupt("truncated matrix generation"))
        }
    }

    @Test func readerFinishedBeforePublishKeepsCompleteTier() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = MatrixRecordStore(storage: storage), estate = UUID(), first = largeTier()
        try await store.prepare()
        try await store.stage(estateID: estate, tier: first, generation: "gen1", now: matrixTestDate)
        try await store.publish(estateID: estate, generation: "gen1", expected: nil)
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen2", now: matrixTestDate)
        let read = try await store.loadGeneration(estateID: estate, generation: "gen1")
        try await store.publish(estateID: estate, generation: "gen2", expected: "gen1")
        #expect(read == first)
    }

}
