// RecallShapeFloatMetricTests.swift
//
// Codable tests for RecallShape.floatMetric.
//
// Codable gates:
//
//   (a) GOLDEN PIN — absent key and explicit "cosine" decode to "cosine";
//       the memberwise initializer also defaults to "cosine".
//
//   (b) UNKNOWN VALUES — RecallShape stores unknown strings verbatim, including
//       when decoded from JSON.
//
//   (c) KNOWN VALUES — "l2" and "dot" survive Codable round-trips.
//
// These tests exercise RecallShape without an estate.

import Testing
import Foundation
@testable import GeniusLocusKit


// MARK: - Suite

@Suite("RecallShape.floatMetric — Codable contract")
struct RecallShapeFloatMetricTests {


    // MARK: (a) GOLDEN PIN — absent key and explicit "cosine" are identical

    /// A payload with no floatMetric key decodes with the "cosine" default.
    @Test("absent floatMetric key decodes to 'cosine' default — GOLDEN PIN")
    func absentKeyDecodesToCosine() throws {
        let json = #"{"laneWeights":{}}"#
        let shape = try JSONDecoder().decode(RecallShape.self, from: Data(json.utf8))
        #expect(shape.floatMetric == "cosine")
    }

    /// An explicit "cosine" in the payload must survive JSONDecoder.
    @Test("explicit 'cosine' round-trips without change")
    func explicitCosineRoundTrips() throws {
        let json = #"{"floatMetric":"cosine"}"#
        let shape = try JSONDecoder().decode(RecallShape.self, from: Data(json.utf8))
        #expect(shape.floatMetric == "cosine")
    }

    /// The memberwise init default must be "cosine".
    @Test("memberwise init default is 'cosine'")
    func memberwiseInitDefault() {
        #expect(RecallShape().floatMetric == "cosine")
    }

    /// Payload with ONLY binaryMetric (pre-floatMetric payload shape) must decode
    /// with floatMetric == "cosine". This exercises the decode-tolerant path.
    @Test("pre-field payload (binaryMetric only) decodes floatMetric as 'cosine'")
    func preFieldPayloadDecodesFloat() throws {
        let json = #"{"binaryMetric":"jaccard"}"#
        let shape = try JSONDecoder().decode(RecallShape.self, from: Data(json.utf8))
        #expect(shape.binaryMetric == "jaccard")
        #expect(shape.floatMetric == "cosine")
    }

    // MARK: (b) UNKNOWN DEGRADES — RecallShape stores verbatim; degradation is at read-time

    /// RecallShape stores any string verbatim. Unknown values should not cause
    /// a decode failure — the shape contract forbids decode errors.
    @Test("unknown floatMetric string stored verbatim without error")
    func unknownStoredVerbatim() {
        let shape = RecallShape(floatMetric: "xyz")
        #expect(shape.floatMetric == "xyz")
    }

    @Test("empty string floatMetric stored verbatim without error")
    func emptyStringStoredVerbatim() {
        #expect(RecallShape(floatMetric: "").floatMetric == "")
    }

    @Test("unknown floatMetric decodes from JSON without error")
    func unknownDecodesWithoutError() throws {
        let json = #"{"floatMetric":"mystery"}"#
        let shape = try JSONDecoder().decode(RecallShape.self, from: Data(json.utf8))
        #expect(shape.floatMetric == "mystery")
    }

    // MARK: Known values round-trip

    @Test("'l2' survives JSONEncoder/JSONDecoder round-trip")
    func l2RoundTrip() throws {
        let shape = RecallShape(floatMetric: "l2")
        let decoded = try JSONDecoder().decode(RecallShape.self,
                          from: try JSONEncoder().encode(shape))
        #expect(decoded.floatMetric == "l2")
    }

    @Test("'dot' survives JSONEncoder/JSONDecoder round-trip")
    func dotRoundTrip() throws {
        let shape = RecallShape(floatMetric: "dot")
        let decoded = try JSONDecoder().decode(RecallShape.self,
                          from: try JSONEncoder().encode(shape))
        #expect(decoded.floatMetric == "dot")
    }

}
