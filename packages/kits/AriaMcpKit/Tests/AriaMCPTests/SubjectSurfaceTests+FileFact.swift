// SubjectSurfaceTests+FileFact.swift: the moot_file_fact subject contract.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SubjectSurfaceTests {

    // MARK: - moot_file_fact subject contract

    /// Twin of Rust `file_fact_oversize_subject_returns_contract_error`
    /// (`rust/tests/subject_surface_tests/file_fact_subject.rs`): both ports
    /// refuse an oversize subject with the same code, path and text.
    @Test func fileFactOversizeSubjectReturnsContractError() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "fact-subject-oversize"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let oversize = String(repeating: "x", count: DrawerStore.subjectLengthContract + 1)
        // The v2 decoder checks the subject length and throws JSONRPCError
        // before dispatch, so the refusal never becomes an isError result.
        do {
            let result = try await dispatcher.dispatch(
                name: "moot_file_fact",
                arguments: .object([
                    "subject": .string(oversize),
                    "predicate": .string("worksAt"),
                    "object": .string("Acme"),
                ]))
            Issue.record("oversize fact subject must throw an invalid-argument error, got: \(result)")
        } catch let error as JSONRPCError {
            #expect(error.code == -32602)
            #expect(error.data?.objectValue?["path"]?.stringValue == "$.subject")
            // En dash U+2013; 120 is the subject length contract.
            #expect(error.message == "Argument 'subject' must contain 1\u{2013}120 characters.")
        }
    }
}
