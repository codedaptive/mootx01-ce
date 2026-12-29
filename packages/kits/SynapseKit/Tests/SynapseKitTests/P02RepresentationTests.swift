// P02RepresentationTests.swift
//
// The P02 explicit RI representation suite: the known-vector round trip, the shared storage payload
// bytes and the rejected payloads. Ranking and replacement: +RankingAndReplacement; helpers:
// +Fixtures; the shared fixture file: +P02Fixture.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import SynapseKit

@Suite("P02 explicit RI representations", .serialized)
struct P02RepresentationTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test("known coefficients decode within declared precision without changing profile identity")
    func knownVectorRoundTrip() throws {
        let f = try P02Fixture.load()
        #expect(Set(RIRepresentation.allCases.map(\.rawValue)) == Set(f.profiles.map(\.name)))
        #expect(RIRepresentation.fp32_2048.modelID == "random-indexing-v1")
        #expect(Set(RIRepresentation.allCases.map(\.modelID)).count == 3)
        for profile in f.profiles {
            let representation = try #require(RIRepresentation(rawValue: profile.name))
            #expect(representation.dimensions == profile.dimensions)
            let vector = expanded(f.knownQuantization.prefix, profile.dimensions)
            let payload = try representation.encode(vector)
            #expect(payload.bytes.count == profile.payloadBytes)
            #expect(payload.dim == UInt32(profile.dimensions))
            #expect(payload.kind == representation.kind)
            if profile.kind == "int8" {
                #expect(Array(payload.bytes.prefix(4)).map { Int8(bitPattern: $0) } == f.knownQuantization.coefficients)
                let scale = try #require(payload.scale)
                #expect(abs(scale - f.knownQuantization.scale) <= 0.0000001)
            } else { #expect(payload.scale == nil) }
            let decoded = try representation.decode(payload)
            try #require(decoded.count == vector.count)
            #expect(zip(decoded, vector).allSatisfy { abs($0.0 - $0.1) <= profile.maximumAbsoluteError })
        }
    }

    @Test("storagePayload writes the shared fixture bytes for every RI identity and FP32 for any other model")
    func storagePayloadMatchesSharedBytes() throws {
        let f = try P02Fixture.load()
        #expect(Set(f.storagePayload.compactMap { RIRepresentation.resolve(modelID: $0.modelId) }) == Set(RIRepresentation.allCases))
        for expected in f.storagePayload {
            let payload = try RIRepresentation.storagePayload(
                floats: expanded(f.knownQuantization.prefix, expected.dimensions), modelID: expected.modelId)
            #expect(payload.kind == (expected.kind == "int8" ? .int8 : .float32), "\(expected.modelId)")
            #expect(payload.dim == UInt32(expected.dimensions))
            #expect(payload.scale?.bitPattern == expected.scaleBits, "\(expected.modelId)")
            let prefix = hexBytes(expected.prefixHex)
            #expect(payload.bytes.count == expected.byteCount, "\(expected.modelId)")
            #expect(Array(payload.bytes.prefix(prefix.count)) == prefix, "\(expected.modelId)")
            #expect(payload.bytes.dropFirst(prefix.count).allSatisfy { $0 == 0 })
        }
    }

    @Test("invalid dimensions, bytes, scale and nonfinite inputs are rejected before storage")
    func rejectsIncompatiblePayloads() throws {
        let f = try P02Fixture.load()
        for representation in RIRepresentation.allCases {
            let n = representation.dimensions
            let valid: VectorPayload
            if representation.kind == .float32 {
                valid = VectorPayload(floats: expanded(f.knownQuantization.prefix, n))
            } else {
                valid = VectorPayload(kind: .int8, dim: UInt32(n),
                    bytes: f.knownQuantization.coefficients.map { UInt8(bitPattern: $0) } + Array(repeating: 0, count: n - 4),
                    scale: f.knownQuantization.scale)
            }
            try representation.validate(valid)
            let malformed = [
                VectorPayload(kind: valid.kind, dim: UInt32(n + 1), bytes: valid.bytes, scale: valid.scale),
                VectorPayload(kind: valid.kind, dim: UInt32(n), bytes: Array(valid.bytes.dropLast()), scale: valid.scale),
                VectorPayload(kind: valid.kind == .int8 ? .float32 : .int8, dim: valid.dim, bytes: valid.bytes, scale: valid.scale),
            ]
            for payload in malformed { #expect(throws: (any Error).self) { try representation.validate(payload) } }
            if valid.kind == .int8 {
                let invalidScales: [Float?] = [nil, 0, -1, .infinity, .nan]
                for scale in invalidScales {
                    let payload = VectorPayload(kind: .int8, dim: valid.dim, bytes: valid.bytes, scale: scale)
                    #expect(throws: (any Error).self) { try representation.validate(payload) }
                }
            } else {
                let nonfinite = VectorPayload(floats: [.infinity] + Array(repeating: 0, count: n - 1))
                #expect(throws: (any Error).self) { try representation.validate(nonfinite) }
            }
            #expect(throws: (any Error).self) { _ = try representation.encode(Array(repeating: 0, count: n - 1)) }
            #expect(throws: (any Error).self) { _ = try representation.encode([.nan] + Array(repeating: 0, count: n - 1)) }
        }
    }
}
