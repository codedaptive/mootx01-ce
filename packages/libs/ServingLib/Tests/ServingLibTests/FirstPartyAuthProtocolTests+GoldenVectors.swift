import Testing
import Foundation
import ServingLib
import ServingLibTestSupport

extension FirstPartyAuthProtocolTests {

    static var vectorFileURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/ARIA_MCP_FIRST_PARTY_AUTH_V1.json")
            .standardizedFileURL
    }

    static func hex(_ bytes: [UInt8]) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    @Test("Golden vectors regenerate on request")
    func emitGoldenVectors() throws {
        guard ProcessInfo.processInfo.environment["MOOTX01_EMIT_VECTORS"] == "1" else { return }
        let json = try JSONSerialization.data(
            withJSONObject: Self.computedVectors(),
            options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        )
        try json.write(to: Self.vectorFileURL)
    }

    @Test("Committed golden vectors match the implementation")
    func goldenVectorsMatchImplementation() throws {
        let data = try Data(contentsOf: Self.vectorFileURL)
        let onDisk = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let computed = Self.computedVectors()
        let expected = try JSONSerialization.data(
            withJSONObject: computed, options: [.sortedKeys, .withoutEscapingSlashes]
        )
        let actual = try JSONSerialization.data(
            withJSONObject: onDisk ?? [:], options: [.sortedKeys, .withoutEscapingSlashes]
        )
        #expect(actual == expected, "Committed vectors have drifted from the implementation")
    }
}
