// StreamIDTests.swift
//
// StreamID (StreamID.swift), in the identifier-type suite.

import Testing
import Foundation
@testable import QueueKit

extension IdentifierTypeTests {

    // MARK: - StreamID

    @Test func streamIDRawRepresentable() {
        let s = StreamID(rawValue: "my-stream")
        #expect(s.rawValue == "my-stream")
        #expect(StreamID(rawValue: "my-stream") == s)
        #expect(StreamID(rawValue: "other") != s)
    }

    @Test func streamIDCodableRoundTrip() throws {
        // StreamID uses a single-value container (encodes as a bare
        // JSON string), matching the `stream_id` wire field (`WireFormat`).
        let original = [StreamID(rawValue: "alpha"),
                        StreamID(rawValue: "delta-stream")]
        let data = try JSONEncoder().encode(original)
        let decoded = try JSONDecoder().decode([StreamID].self, from: data)
        #expect(decoded == original)
        // Confirm the single-value (bare string) encoding.
        let single = try JSONEncoder().encode(StreamID(rawValue: "x"))
        #expect(String(data: single, encoding: .utf8) == "\"x\"")
    }
}
