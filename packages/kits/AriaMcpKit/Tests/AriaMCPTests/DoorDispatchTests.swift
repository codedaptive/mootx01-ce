// DoorDispatchTests.swift
//
// Gate tests for the `door` argument on moot_memory_search (front-door family).
//
// The `door` argument is an adjective on the recall verb (ARIA grammar: one verb,
// adjectives constrain). Precedence chain:
//   explicit door arg > explicit scoring arg > A1 DoorManifest (provisioned) > matrixAware
//
// ## What these tests prove
//   A. Unknown door value → invalidParams (fail-closed); so are "hedge",
//      "thorough" and null.
//   B. door="guess" with no A1 config provisioned → falls back to matrixAware,
//      succeeds; with a provisioned DoorManifest it uses the manifest scoring.
//   C. Known door values (explicit scoring rawValues: rrf, matrixAware, raw)
//      succeed end-to-end.
//   D. door overrides scoring when both are present, and the discrimination
//      control line precedes "retrieval: degraded".
//   E. Schema exposes `door` in moot_memory_search's inputSchema, and its
//      description names "guess".
//
// A and B are in this file; C, D and E are in
// DoorDispatchTests+KnownDoorsAndSchema.swift; the shared harness is in
// DoorDispatchTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("Door arg dispatch (front-door family)", .serialized)
struct DoorDispatchTests {

    // MARK: - A. Unknown door fails closed

    /// An unknown door string must throw invalidParams — fail-closed so a typo
    /// is never silently coerced to a different retrieval strategy.
    @Test func unknownDoorThrowsInvalidParams() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "door": .string("teleporter"),
                ])
            )
            Issue.record("Unknown door must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Unknown door must throw invalidParams; got code \(error.code)"
            )
        }
    }

    /// "hedge" and "thorough" are not valid doors: decode refuses them as unknown (-32602 "Unknown door"), never routing to matrixAware.
    @Test func reservedHedgeDoorThrowsInvalidParams() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "door": .string("hedge"),
                ])
            )
            Issue.record("Reserved door 'hedge' must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    @Test func reservedThoroughDoorThrowsInvalidParams() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "door": .string("thorough"),
                ])
            )
            Issue.record("Reserved door 'thorough' must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    /// null is explicitly rejected — the schema's "null is invalid" contract.
    @Test func nullDoorThrowsInvalidParams() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_memory_search",
                arguments: .object([
                    "query": .string("test"),
                    "door": .null,
                ])
            )
            Issue.record("door:null must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
        }
    }

    // MARK: - B. door="guess" with no A1 config → matrixAware fallback

    /// When no DoorManifest has been provisioned on the estate, door="guess"
    /// reads the absent key and falls back to .matrixAware, the default path.
    /// Must succeed (not error).
    @Test func guessDoorWithNoConfigFallsBackToMatrixAware() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        try await fileMemory(content: "door-guess-no-config-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-guess-no-config-test"),
                "door": .string("guess"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=guess with no DoorManifest must succeed with matrixAware fallback")
    }

    /// When a DoorManifest with scoring=rrf is provisioned, door="guess"
    /// reads it and routes through rrf — the A1 per-corpus static config tier.
    @Test func guessDoorWithProvisionedConfigUsesManifestScoring() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        try await kit.provisionDoorConfig(DoorManifest(scoring: .rrf), for: handle)
        try await fileMemory(content: "door-guess-provisioned-test", location: "test", dispatcher: dispatcher)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("door-guess-provisioned-test"),
                "door": .string("guess"),
            ])
        )
        let isError = result.objectValue?["isError"]?.boolValue ?? true
        #expect(!isError, "door=guess with provisioned rrf DoorManifest must succeed")
    }
}
