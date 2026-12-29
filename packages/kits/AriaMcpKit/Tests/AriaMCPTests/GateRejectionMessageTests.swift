// GateRejectionMessageTests.swift
//
// Illegal-state-transition error message parity.
//
// Verifies that moot_update_memory returns actionable English messages
// (not Swift type-chain strings like "GateViolation.basisViolation(...)") when
// the mutation is rejected by the gate automaton. Each test triggers a specific
// illegal transition from the message table and asserts:
//   1. The result has isError == true.
//   2. The message contains NO Swift type name (basisViolation, illegalTransition,
//      GateViolation, LocusKitError, InvalidContent in the user-visible sense).
//   3. The message contains the expected actionable English phrase.
//
// Parity requirement: the Rust port's describe_gate_rejection emits the exact
// same phrases.
//
// v2: moot_update_memory routes through AriaV2MemoryMutations.update(), whose
// lower-call failure goes through AriaV2MemoryMutations.refusal. A recognised
// gate violation is the `gate_refused` refusal carrying the table's phrase
// ("reject failed: cannot reject an active memory; ..."); any other failure is
// the generic `mutation_unavailable`.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("Gate-rejection error messages — Wave D parity", .serialized)
struct GateRejectionMessageTests {

    // MARK: - Tests

    /// Active → reject is a gate violation: `gate_refused` with the table's
    /// full phrase, identical to the Rust v2 surface.
    @Test
    func activeRejectEmitsActionableMessage() async throws {
        let dispatcher = try await makeDispatcher()
        let id = try await fileActiveMemory(dispatcher)
        let result = try await updateMemory(dispatcher, id: id, mutation: "reject")
        assertGateRejection(result, expectedPhrase: "cannot reject an active memory")
        let message = result.objectValue?["structuredContent"]?.objectValue?["error"]?
            .objectValue?["message"]?.stringValue
        #expect(message == "reject failed: cannot reject an active memory; contest or withdraw it first")
    }

    /// Resolve from active fails its source-state guard, not the lifecycle
    /// automaton, so nothing is named: it stays `mutation_unavailable`.
    @Test
    func nonGateFailureStaysMutationUnavailable() async throws {
        let dispatcher = try await makeDispatcher()
        let id = try await fileActiveMemory(dispatcher)
        let result = try await updateMemory(dispatcher, id: id, mutation: "resolve")
        #expect(refusalCode(result) == "mutation_unavailable", "got: \(result)")
    }

    /// Smoke test: verify the full reject dispatch path does not crash.
    @Test func smokeRejectDispatch() async throws {
        let dispatcher = try await makeDispatcher()
        let id = try await fileActiveMemory(dispatcher)
        // Dispatches via the top-level tools/call path (moot_update_memory),
        // exercising the full VerbError catch path.
        // v2 arg name: memory_id (not id).
        let result = try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(id),
                "mutation": .string("reject"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue == true
        #expect(isError, "active → reject must produce a tool error; got: \(result)")
    }

    /// Rejected → reject is a gate violation: `gate_refused`, "already rejected".
    @Test
    func rejectedRejectEmitsActionableMessage() async throws {
        let dispatcher = try await makeDispatcher()
        let id = try await fileActiveMemory(dispatcher)
        // Move to Contested (Active → Contest is legal).
        let contestResult = try await updateMemory(dispatcher, id: id, mutation: "contest")
        let contestedIsSuccess = contestResult.objectValue?["isError"]?.boolValue == false
        #expect(contestedIsSuccess, "contest must succeed on active row; got: \(contestResult)")
        // Move to Rejected (Contested → Reject is legal).
        let rejectResult = try await updateMemory(dispatcher, id: id, mutation: "reject")
        let rejectedIsSuccess = rejectResult.objectValue?["isError"]?.boolValue == false
        #expect(rejectedIsSuccess, "reject must succeed on contested row; got: \(rejectResult)")

        // Rejected → Reject is illegal; gate violation → "already rejected".
        let result = try await updateMemory(dispatcher, id: id, mutation: "reject")
        assertGateRejection(result, expectedPhrase: "already rejected")
    }

    /// Non-gate error (missing id) must NOT produce gate-rejection text.
    ///
    /// Verifies that the path for non-existent memories does not produce any
    /// gate-rejection phrasing ("cannot reject"); an absent row is refused
    /// before the lower call.
    /// v2 arg name: memory_id (not id).
    @Test func nonGateErrorDoesNotProduceGateRejectionPhrase() async throws {
        let dispatcher = try await makeDispatcher()
        // v2 arg name: memory_id (not id).
        let result = try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string("00000000-0000-0000-0000-000000000000"),
                "mutation": .string("confirm"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue == true
        #expect(isError, "update of missing row must fail")

        let msg = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(
            !msg.contains("cannot reject"),
            "non-gate error must not produce gate-rejection phrasing; got: \(msg)"
        )
    }

    // MARK: - internal enum-case prefix stripping

    /// capture with an empty room must surface a plain English error, not a
    /// "InvalidContent: room must not be empty" internal-variant prefix.
    /// In v2 the decoder validates location before dispatch and throws JSONRPCError.
    @Test func captureWithEmptyRoomStripsInvalidContentPrefix() async throws {
        let dispatcher = try await makeDispatcher()
        do {
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string("test content"),
                    "subject": .string("test content"),
                    "location": .string(""),  // empty location triggers validator
                ])
            )
            let isError = result.objectValue?["isError"]?.boolValue == true
            // If the error fires, the message must not contain the internal prefix.
            if isError {
                let msg = result.objectValue?["content"]?
                    .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
                #expect(!msg.contains("InvalidContent:"),
                        "User-facing error must not expose 'InvalidContent:' prefix; got: \(msg)")
                #expect(!msg.contains("BasisViolation:"),
                        "User-facing error must not expose 'BasisViolation:' prefix; got: \(msg)")
            }
        } catch let error as JSONRPCError {
            // v2 decoder caught this before dispatch — message must not contain internal prefixes.
            #expect(!error.message.contains("InvalidContent:"),
                    "Thrown error must not expose 'InvalidContent:' prefix; got: \(error.message)")
            #expect(!error.message.contains("BasisViolation:"),
                    "Thrown error must not expose 'BasisViolation:' prefix; got: \(error.message)")
        }
    }

    /// The accepted row of the message table: the gate admits
    /// accepted --contest--> (cookbook §9.3), so only a reject from accepted
    /// carries the audit-grade message. It offers no contest
    /// (leaving accepted does not open the erase) and names the owner path.
    /// A refusal from accepted on any other verb takes the generic row.
    @Test func acceptedRejectMessageNamesTheOwnerPathNotContest() throws {
        let reject = try #require(ToolDispatcher.describeGateRejection(
            verb: "update", reason: "illegal state transition: accepted --reject-->"))
        #expect(reject == "update failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them")
        #expect(!reject.contains("contest"))
        let other = try #require(ToolDispatcher.describeGateRejection(
            verb: "update", reason: "illegal state transition: accepted --tombstone-->"))
        #expect(other == "update failed: the memory's current state (accepted) does not allow this mutation; check it with moot_memory_search")
        let contest = try #require(ToolDispatcher.describeGateRejection(
            verb: "update", reason: "illegal state transition: accepted --contest-->"))
        #expect(!contest.contains("cannot be rejected"), "accepted --contest--> is legal; it never takes the reject message")
    }
}
