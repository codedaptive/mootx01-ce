// TemplateMaskTests+RegistryTemplateBits.swift
// FactExtractorModelStore.recordTemplateBits and recordedTemplateBits: the union, its survival across upserts, and the refusals.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension TemplateMaskTests {

    // MARK: - Registry record of template bits

    private func registry(_ url: URL) async throws -> (FactExtractorModelStore, any Storage) {
        let storage = TestStorage.sqlite(url)
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        return (FactExtractorModelStore(storage: storage), storage)
    }

    private func row(_ recipe: String) -> FactExtractorModelRow {
        FactExtractorModelRow(recipeID: recipe, providerID: "p", modelID: "m", modelVersion: "1",
            schemaVersion: "s", extractorKind: "specializedModel", maximumInputCharacters: 100,
            maximumFactsPerSource: 4)
    }

    @Test("recorded template bits are the union of every row and survive upsert")
    func recordedBitsUnion() async throws {
        let url = TestStorage.tempURL()
        let (store, _) = try await registry(url)
        #expect(try await store.recordedTemplateBits().isEmpty)
        try await store.upsert(row("a")); try await store.upsert(row("b"))
        try await store.recordTemplateBits(recipeID: "a", bits: ["age": 0, "birthday": 2])
        try await store.recordTemplateBits(recipeID: "b", bits: ["age": 0, "health": 29])
        #expect(try await store.recordedTemplateBits() == ["age": 0, "birthday": 2, "health": 29])
        // Re-registering a recipe keeps its record.
        try await store.upsert(row("a"))
        _ = try await store.activate(recipeID: "a")
        #expect(try await store.recordedTemplateBits()["birthday"] == 2)
        // A later library that drops a template keeps its bit on record for the same recipe.
        try await store.recordTemplateBits(recipeID: "a", bits: ["age": 0])
        #expect(try await store.recordedTemplateBits()["birthday"] == 2)
        await #expect(throws: LocusKitError.self) { try await store.recordTemplateBits(recipeID: "a", bits: ["education": 2]) }
    }

    @Test("recording refuses a missing row, an out-of-range bit and a contradicting record")
    func recordRefusals() async throws {
        let url = TestStorage.tempURL()
        let (store, _) = try await registry(url)
        await #expect(throws: LocusKitError.self) { try await store.recordTemplateBits(recipeID: "absent", bits: ["age": 0]) }
        try await store.upsert(row("a")); try await store.upsert(row("b"))
        await #expect(throws: LocusKitError.self) { try await store.recordTemplateBits(recipeID: "a", bits: ["age": 63]) }
        try await store.recordTemplateBits(recipeID: "a", bits: ["age": 0])
        try await store.recordTemplateBits(recipeID: "b", bits: ["age": 1])
        await #expect(throws: LocusKitError.self) { try await store.recordedTemplateBits() }
    }
}
