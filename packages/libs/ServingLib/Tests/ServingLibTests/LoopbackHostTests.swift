import Foundation
import Testing
import ServingLib

@Suite("Loopback Host guard")
struct LoopbackHostTests {

    private static let vectorURL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .appendingPathComponent("../Conformance/loopback_host_vectors.json")
        .standardizedFileURL

    @Test func isLoopbackHostMatchesSharedFixture() throws {
        let root = try #require(try JSONValue.parse(Data(contentsOf: Self.vectorURL)).objectValue)
        let cases = try #require(root["cases"]?.arrayValue)
        #expect(cases.count >= 50, "fixture must carry at least 50 cases; got \(cases.count)")
        for (index, testCase) in cases.enumerated() {
            let object = try #require(testCase.objectValue, "case \(index) is not an object")
            let hostField = try #require(object["host"], "case \(index) has no host key")
            let host = hostField == .null ? nil : try #require(hostField.stringValue, "case \(index) host")
            let expected = try #require(object["loopback"]?.boolValue, "case \(index) has no loopback")
            #expect(isLoopbackHost(host) == expected, "case \(index): \(Self.escaped(host)) expects \(expected)")
        }
    }

    private static func escaped(_ host: String?) -> String {
        guard let host else { return "nil (absent Host)" }
        return "\"" + host.unicodeScalars.map { scalar in
            (0x20...0x7E).contains(scalar.value)
                ? String(Character(scalar))
                : "\\u{\(String(scalar.value, radix: 16, uppercase: true))}"
        }.joined() + "\""
    }
}
