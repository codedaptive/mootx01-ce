// InMemoryTableNameRegistrationTests+UndeclaredTable.swift
//
// InMemoryTableNameRegistrationTests: update and delete on an undeclared table. The suite and its helpers are in InMemoryTableNameRegistrationTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

extension InMemoryTableNameRegistrationTests {

    // MARK: Update and delete on an undeclared table

    /// An UPDATE and a DELETE on a table the storage was never given are each refused with
    /// invalidQuery naming the operation and the table. The refusal is the InMemory exception
    /// in the conformance runner: the backend holds only declared tables, so the no-key
    /// fixtures do not run an undeclared table here. A refused write creates no table, which
    /// the count probe shows.
    @Test("update and delete on an undeclared table are refused and create no table")
    func inMemoryRefusesUpdateAndDeleteOnAnUndeclaredTable() async throws {
        let storage = makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "IMUndeclaredWrite", version: 1, tables: []))
        let name = "ghost"
        let byName = StoragePredicate.eq(Column(table: name, name: "name"), .text("a"))

        do {
            _ = try await storage.rowStore.update(table: name, values: ["v": .text("9")], where: byName)
            Issue.record("UPDATE on the undeclared table \(name) was accepted")
        } catch StorageError.invalidQuery(let detail) {
            #expect(detail == "update: table ghost not found", "UPDATE refusal detail was \(detail)")
        } catch {
            Issue.record("UPDATE on the undeclared table \(name) threw \(error), expected invalidQuery")
        }

        do {
            _ = try await storage.rowStore.delete(table: name, where: byName)
            Issue.record("DELETE on the undeclared table \(name) was accepted")
        } catch StorageError.invalidQuery(let detail) {
            #expect(detail == "delete: table ghost not found", "DELETE refusal detail was \(detail)")
        } catch {
            Issue.record("DELETE on the undeclared table \(name) threw \(error), expected invalidQuery")
        }

        #expect(await isAbsent(name, in: storage), "a refused write must not create the table \(name)")
    }
}
