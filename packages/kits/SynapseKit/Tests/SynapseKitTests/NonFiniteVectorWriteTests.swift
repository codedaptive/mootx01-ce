// NonFiniteVectorWriteTests.swift
//
// Finite floats only (SYNAPSEKIT_SPEC B-13g): every float write path refuses a
// NaN or infinite float with `SynapseKitError.nonFiniteVector` before any row
// is written, and a batch holding one such vector writes nothing.
//
// Failure modes pinned:
//   1. A float32 payload carrying NaN or ±infinity reaches the table through
//      addPayload / addPayloads / replaceModelVectors / reconcileModelVectors.
//   2. A batch with one bad vector writes its good vectors anyway.
//   3. A container centroid, an RI representation, an int8 payload scale or
//      a span scale that is not finite is stored or refused with a different
//      error.
//   4. A binary write is refused by the check (binary bytes are not floats).
//
// This file declares the suite and the single-write cases. Batch, replace, reconcile, container, span
// and RI paths: +OtherWritePaths; helpers: +Fixtures.

import Testing
import EngramLib
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("Non-finite float vectors are refused at write time", .serialized, .scratchDirectory)
struct NonFiniteVectorWriteTests {
    let now = Date(timeIntervalSince1970: 1_800_000_000)

    @Test("addPayload refuses NaN, +inf and -inf float32 payloads and writes nothing")
    func addPayloadRefusesNonFinite() async throws {
        let store = try await makeStore()
        for (index, bad) in [Float.nan, .infinity, -.infinity].enumerated() {
            let item = "bad-\(index)"
            await #expect(performing: {
                try await store.addPayload(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: [1, bad, 0]),
                                           modelID: "f-m", modelVersion: "1", filedAt: now)
            }, throws: isNonFinite)
            #expect(try await store.getPayload(itemID: item, vectorIndex: 0, modelID: "f-m") == nil)
        }
        // A finite float32 payload still writes.
        try await store.addPayload(itemID: "good", vectorIndex: 0, payload: VectorPayload(floats: [1, 0, 0]),
                                   modelID: "f-m", modelVersion: "1", filedAt: now)
        #expect(try await store.getPayload(itemID: "good", vectorIndex: 0, modelID: "f-m") != nil)
    }

    @Test("addPayload refuses a container-kind payload whose coefficients are not finite")
    func addPayloadRefusesNonFiniteContainerKind() async throws {
        let store = try await makeStore()
        let raw = VectorPayload(floats: [0, .nan])
        await #expect(performing: {
            try await store.addPayload(itemID: "c", vectorIndex: 0,
                                       payload: VectorPayload(kind: .container, dim: raw.dim, bytes: raw.bytes),
                                       modelID: "c-m", modelVersion: "1", filedAt: now)
        }, throws: isNonFinite)
        #expect(try await store.getPayload(itemID: "c", vectorIndex: 0, modelID: "c-m") == nil)
    }

    @Test("int8 payloads: the elements cannot be NaN, the scale is checked")
    func int8ScaleMustBeFinite() async throws {
        let store = try await makeStore()
        let bytes: [UInt8] = [1, 2, 3].map { UInt8(bitPattern: $0) }
        await #expect(performing: {
            try await store.addPayload(itemID: "q", vectorIndex: 0,
                                       payload: VectorPayload(kind: .int8, dim: 3, bytes: bytes, scale: .infinity),
                                       modelID: "q-m", modelVersion: "1", filedAt: now)
        }, throws: isNonFinite)
        #expect(try await store.getPayload(itemID: "q", vectorIndex: 0, modelID: "q-m") == nil)
        try await store.addPayload(itemID: "q", vectorIndex: 0,
                                   payload: VectorPayload(kind: .int8, dim: 3, bytes: bytes, scale: 0.5),
                                   modelID: "q-m", modelVersion: "1", filedAt: now)
        #expect(try await store.getPayload(itemID: "q", vectorIndex: 0, modelID: "q-m") != nil)
    }

    @Test("a binary write is untouched by the finite check")
    func binaryWriteUnaffected() async throws {
        let store = try await makeStore()
        // All-ones bytes read as float32 words would be NaN; binary is not float.
        let engram = try Engram(wireBytes: [UInt8](repeating: 0xFF, count: 32))
        try await store.addVector(itemID: "b", engram: engram, modelID: "b-m", modelVersion: "1", filedAt: now)
        #expect(try await store.getVector(itemID: "b", modelID: "b-m") == engram)
    }

    @Test("addPayloads with one non-finite vector writes nothing")
    func addPayloadsBatchIsAllOrNothing() async throws {
        let store = try await makeStore()
        let batch = [floatInput("a", [1, 0]), floatInput("b", [0, .nan]), floatInput("c", [0, 1])]
        await #expect(performing: { try await store.addPayloads(batch) }, throws: isNonFinite)
        for item in ["a", "b", "c"] {
            #expect(try await store.getPayload(itemID: item, vectorIndex: 0, modelID: "f-m") == nil)
        }
    }
}
