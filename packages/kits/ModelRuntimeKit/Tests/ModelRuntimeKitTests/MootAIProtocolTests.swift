import Foundation
import Testing
@testable import ModelRuntimeKit

/// Worker protocol 6 against the frames both ports share
/// (`Conformance/worker_protocol_v6.json`; Rust twin:
/// `model_runtime_kit::protocol` `protocol_6_frames_match_the_shared_fixture`).
@Suite("Worker protocol 6")
struct MootAIProtocolTests {
    private typealias P = MootAIProtocol

    private static func fixture() throws -> [String: Any] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/worker_protocol_v6.json")
        return try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
    }

    /// `value` decoded as `T` and encoded again, as a JSON object.
    private static func roundTrip<T: Codable>(_ type: T.Type, _ value: Any) throws -> NSDictionary {
        let decoded = try JSONDecoder().decode(T.self, from: JSONSerialization.data(withJSONObject: value))
        return try #require(try JSONSerialization.jsonObject(with: JSONEncoder().encode(decoded)) as? NSDictionary)
    }

    @Test("every shared frame decodes and encodes back to the same JSON object")
    func framesMatchTheSharedFixture() throws {
        let fixture = try Self.fixture()
        #expect(fixture["version"] as? Int == Int(P.version))
        let frames = try #require(fixture["frames"] as? [[String: Any]])
        #expect(frames.count == 9)
        for row in frames {
            let frame = try #require(row["frame"] as? [String: Any])
            let encoded = row["kind"] as? String == "request"
                ? try Self.roundTrip(P.Request.self, frame) : try Self.roundTrip(P.Response.self, frame)
            #expect(encoded == frame as NSDictionary, "\(row["name"] ?? "")")
        }
    }

    /// Classification scores preserve their IEEE 754 bits through decoding and encoding.
    @Test func aClassificationScoreCrossesTheWireBitForBit() throws {
        let rows = try #require(try Self.fixture()["classificationScores"] as? [[String: String]])
        #expect(rows.count == 4)
        for row in rows {
            let text = try #require(row["text"])
            let hex = try #require(row["ieee754"])
            let bits = try #require(UInt64(hex, radix: 16))
            let json = """
            {"protocolVersion":6,"requestId":21,"classification":{"scores":[{"labelId":"true","value":\(text)}],"coveredLabels":1,"truncated":false}}
            """
            let response = try JSONDecoder().decode(P.Response.self, from: Data(json.utf8))
            #expect(try #require(response.classification?.scores.first).value.bitPattern == bits, "\(text)")
            let again = try JSONDecoder().decode(P.Response.self, from: JSONEncoder().encode(response))
            #expect(try #require(again.classification?.scores.first).value.bitPattern == bits, "\(text)")
        }
    }

    @Test("a worker child's placements cross the wire on its next response, once")
    func placementsCrossTheWire() throws {
        let record = ModelPlacements()
        let placement = ModelPlacement(model: "llmlingua", requestedUnit: .neuralEngine, unit: .gpu, fallbackReason: "neural-engine: busy")
        record.record(placement)
        let first = P.Response.acknowledgement(requestID: 1, packageID: "p").carryingPlacements(from: record)
        #expect(first.placements == [placement])
        let decoded = try JSONDecoder().decode(P.Response.self, from: JSONEncoder().encode(first))
        #expect(decoded.placements == [placement])
        let json = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(first)) as? [String: Any])
        let sent = try #require((json["placements"] as? [[String: Any]])?.first)
        #expect(sent["requestedUnit"] as? String == "neural-engine" && sent["unit"] as? String == "gpu")
        // Taken once: the next response carries none, and the field is absent.
        let second = P.Response.acknowledgement(requestID: 2, packageID: "p").carryingPlacements(from: record)
        #expect(second.placements == nil)
        #expect(record.all() == [placement])
    }
}
