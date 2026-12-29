import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MatrixRecordStoreGenerationDeleteTests: publish retiring the replaced generation, a failed publish
// guard deleting nothing, and prune. Readers racing a publish are in
// MatrixRecordStoreGenerationDeleteTests+ReaderPublish.swift; tiers and row counts in the Support file.

@Suite struct MatrixRecordStoreGenerationDeleteTests {
    @Test func publishRetiresReplacedGeneration() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = MatrixRecordStore(storage: storage)
        let estate = UUID(), otherEstate = UUID()
        let first = smallTier(), second = MatrixTier()
        try await store.prepare()
        _ = try await store.recordCalibration(estateID: estate, modelID: "model", confidence: 0.8, outcome: .success, now: matrixTestDate)
        let calibration = try await store.loadCalibration(estateID: estate)
        try await store.stage(estateID: estate, tier: first, generation: "gen1", now: matrixTestDate)
        try await store.publish(estateID: estate, generation: "gen1", expected: nil)
        try await store.stage(estateID: otherEstate, tier: first, generation: "gen1", now: matrixTestDate)
        try await store.publish(estateID: otherEstate, generation: "gen1", expected: nil)
        try await store.stage(estateID: estate, tier: second, generation: "gen2", now: matrixTestDate)
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 1)
        #expect(try await rowCount(storage, "matrix_cells", otherEstate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", otherEstate, "gen1") == 1)
        try await store.publish(estateID: estate, generation: "gen2", expected: "gen1")
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 0)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 0)
        #expect(try await store.load(estateID: estate) == second)
        #expect(try await rowCount(storage, "matrix_cells", otherEstate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", otherEstate, "gen1") == 1)
        #expect(try await store.loadCalibration(estateID: estate) == calibration)
    }

    @Test func publishGuardFailureDeletesNothing() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = MatrixRecordStore(storage: storage), estate = UUID()
        try await store.prepare()
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen1", now: matrixTestDate)
        try await store.publish(estateID: estate, generation: "gen1", expected: nil)
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen2", now: matrixTestDate)
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 1)
        do {
            try await store.publish(estateID: estate, generation: "gen2", expected: "not-the-active")
            Issue.record("Expected publication conflict")
        } catch let error as MatrixRecordError {
            #expect(error == .publicationConflict)
        }
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 1)
        _ = try await storage.rowStore.update(table: "matrix_generations", values: ["phase": .text("staging")], where: generationPredicate("matrix_generations", estate, "gen2"))
        do {
            try await store.publish(estateID: estate, generation: "gen2", expected: "gen1")
            Issue.record("Expected incomplete generation error")
        } catch let error as MatrixRecordError {
            #expect(error == .corrupt("attempt to publish incomplete generation"))
        }
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 1)
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen2") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen2") == 1)
    }

    @Test func pruneRemovesUnkeptGenerationsAndSparesActive() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = MatrixRecordStore(storage: storage), estate = UUID()
        try await store.prepare()
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen1", now: matrixTestDate)
        try await store.publish(estateID: estate, generation: "gen1", expected: nil)
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen2", now: matrixTestDate)
        try await store.stage(estateID: estate, tier: smallTier(), generation: "gen3", now: matrixTestDate)
        _ = try await storage.rowStore.update(table: "matrix_generations", values: ["phase": .text("staging")], where: generationPredicate("matrix_generations", estate, "gen3"))
        for generation in ["gen1", "gen2", "gen3"] {
            #expect(try await rowCount(storage, "matrix_cells", estate, generation) == 3)
            #expect(try await rowCount(storage, "matrix_generations", estate, generation) == 1)
        }
        try await store.prune(estateID: estate, keeping: [])
        #expect(try await rowCount(storage, "matrix_cells", estate, "gen1") == 3)
        #expect(try await rowCount(storage, "matrix_generations", estate, "gen1") == 1)
        for generation in ["gen2", "gen3"] {
            #expect(try await rowCount(storage, "matrix_cells", estate, generation) == 0)
            #expect(try await rowCount(storage, "matrix_generations", estate, generation) == 0)
        }
    }
}
