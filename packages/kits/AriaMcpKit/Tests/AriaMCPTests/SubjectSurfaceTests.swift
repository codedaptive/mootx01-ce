// SubjectSurfaceTests.swift
//
// Verification suite for the capture + lifecycle subject surface:
//
//   1. moot_file_memory REQUIRES `subject` — absence and contract
//      violations are rejected at the boundary with structured protocol errors.
//   2. moot_update_memory mutation=set_subject round-trips a subject onto
//      a subject-less drawer (the backfill/correction write path).
//   3. moot_memory_list filter=missing_subject enumerates exactly the
//      subject-debt rows, id-only.
//
// Subject-less drawers are minted through the direct GLK capture seam
// (frame without subject) — the same shape the intake verbs produce,
// which deliberately file NULL subjects (debt by design).
//
// This file holds the boundary checks of item 1;
// SubjectSurfaceTests+FileMemoryBoundary.swift the live file_memory refusals,
// SubjectSurfaceTests+SetSubject.swift item 2, SubjectSurfaceTests+DebtAndFilters.swift
// item 3 and the list filters, SubjectSurfaceTests+FileFact.swift the moot_file_fact
// subject contract, and SubjectSurfaceTests+Support.swift the shared harness.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// `.serialized`: tests open live in-memory estates; serial execution avoids
/// contention between concurrent GLK estate opens.
@Suite("Subject surface — file_memory boundary, setSubject, missing_subject", .serialized)
struct SubjectSurfaceTests {

    // MARK: - 1. Boundary requirement

    /// The drawer subject contract is 120 grapheme clusters. Swift's `String.count`
    /// returns grapheme clusters, so the v2 `set_subject` path is correct.
    @Test func subjectLengthCountsGraphemeClustersNotScalars() async throws {
        // A string of 120 grapheme clusters each composed of two Unicode scalars.
        // Under the grapheme-cluster rule this string is at the limit (120 == 120).
        // Under the scalar rule it exceeded the limit (240 > 120).
        // An ASCII fixture proves nothing: it is 120 under both rules.
        let subject = String(repeating: "e\u{0301}", count: 120)
        #expect(subject.count == 120)
        #expect(subject.unicodeScalars.count == 240)

        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-grapheme-cluster"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let id = try await captureWithoutSubject(
            kit: kit, handle: handle, content: "cluster contract test", room: "subject-tests")

        // 120 clusters must be accepted.
        let updated = try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(id),
                "mutation": .string("set_subject"),
                "subject": .string(subject),
            ]))
        #expect(!isError(updated),
            "120 grapheme clusters must be accepted; got: \(text(of: updated))")

        // The subject round-trips back byte-identical.
        let fetched = try await dispatcher.dispatch(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string(id)]))
        #expect(!isError(fetched), "memory_get must succeed after set_subject")
        #expect("\(fetched)".contains(subject),
            "subject must round-trip byte-identical through moot_memory_get")

        // 121 grapheme clusters must be refused by throwing.
        // A set_subject length violation is thrown as a JSONRPCError from
        // AriaV2UpdateMemoryRequest.subject(_:) — it is not a return-path
        // isError result. The thrown message names the length contract.
        let oversize = String(repeating: "e\u{0301}", count: 121)
        await #expect {
            try await dispatcher.dispatch(
                name: "moot_update_memory",
                arguments: .object([
                    "memory_id": .string(id),
                    "mutation": .string("set_subject"),
                    "subject": .string(oversize),
                ]))
        } throws: { error in
            guard let rpcError = error as? JSONRPCError else { return false }
            return rpcError.message.contains("length contract")
        }
    }

    /// Characterization: selected admission rejects missing subject before the runner.
    @Test
    func fileMemoryWithoutSubjectIsRejectedInstructively() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-missing"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect {
            try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object(["content": .string("content without a subject"),
                                    "location": .string("subject-tests")]))
        } throws: { error in
            guard let error = error as? JSONRPCError else { return false }
            return error.code == -32602
                && error.message == "Missing required argument 'subject'."
        }
    }

    /// Characterization: oversized subjects are structured decoder failures, not tool refusals.
    @Test
    func fileMemoryOversizeSubjectReturnsContractError() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "subject-oversize"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let oversize = String(repeating: "x", count: DrawerStore.subjectLengthContract + 1)
        await #expect {
            try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string("some content"),
                    "subject": .string(oversize),
                    "location": .string("subject-tests"),
                ]))
        } throws: { error in
            guard let error = error as? JSONRPCError else { return false }
            return error.code == -32602
                && error.message.contains("exceeds the subject length contract")
                && error.data?.objectValue?["path"]?.stringValue == "$.subject"
                && error.data?.objectValue?["correction"]?.stringValue
                    == "provide at most 120 grapheme clusters"
        }
    }
}
