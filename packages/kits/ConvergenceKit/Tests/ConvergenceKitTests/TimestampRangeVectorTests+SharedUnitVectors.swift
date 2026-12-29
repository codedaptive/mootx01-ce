import Foundation
import Testing

extension TimestampRangeVectorTests {
    // MARK: - Shared timestamp unit vectors (timestamp-unit-vectors.json at the zone root)

    /// Each `wireToMillis` vector decodes from its raw text to the instant it names. Swift keeps
    /// an instant as a Date in seconds, so the fixture's milliseconds are compared here as seconds.
    @Test("timestampUnitWireAcceptsFixture: shared wire vectors decode to the fixture's instants")
    func timestampUnitWireAcceptsFixture() throws {
        for vector in try loadTimestampUnitFixture().wireToMillis {
            try expectSeconds(vector.wire, Double(vector.millis) / 1000)
        }
    }

    /// Each `wireRefused` vector is refused at decode, with the fixture's message in the error text.
    /// The boundary+1 and Int64 vectors are raw text, because a Swift Double cannot hold 2^53+1.
    @Test("timestampUnitWireRefusesFixture: shared wire vectors past the range or off the integer are refused")
    func timestampUnitWireRefusesFixture() throws {
        for vector in try loadTimestampUnitFixture().wireRefused {
            expectDecodeRefusal(vector.wire, containing: vector.detail)
        }
    }

    /// Each `millisToSeconds` vector: an instant encodes as whole seconds, truncated toward zero.
    @Test("timestampUnitMillisTruncateToSeconds: an instant encodes as its whole seconds, truncated toward zero")
    func timestampUnitMillisTruncateToSeconds() throws {
        for vector in try loadTimestampUnitFixture().millisToSeconds {
            let date = Date(timeIntervalSince1970: Double(vector.millis) / 1000)
            let wire = try encodedWire(date)
            #expect(wire == #"{"kind":"timestamp","payload":\#(vector.seconds)}"#,
                    "\(vector.name): \(vector.millis) ms encoded as \(wire), expected seconds \(vector.seconds)")
        }
    }
}

// MARK: - Shared timestamp unit fixture

/// The shared timestamp unit vectors, which the Rust port reads from the same file. Only the
/// sections the Swift twins use are decoded; the Rust-only sections are ignored.
private struct TimestampUnitFixture: Decodable {
    struct WireToMillis: Decodable {
        let name: String
        let wire: String
        let millis: Int64
    }

    struct WireRefused: Decodable {
        let name: String
        let wire: String
        let detail: String
    }

    struct MillisToSeconds: Decodable {
        let name: String
        let millis: Int64
        let seconds: Int64
    }

    let wireToMillis: [WireToMillis]
    let wireRefused: [WireRefused]
    let millisToSeconds: [MillisToSeconds]
}

/// Loads the shared fixture. The path is found from this source file: three levels up from
/// Tests/ConvergenceKitTests/<file> is the ConvergenceKit zone root.
private func loadTimestampUnitFixture() throws -> TimestampUnitFixture {
    let zoneRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
    let data = try Data(contentsOf: zoneRoot.appendingPathComponent("timestamp-unit-vectors.json"))
    return try JSONDecoder().decode(TimestampUnitFixture.self, from: data)
}
