import Foundation
import Testing
@testable import VaultKit

@Suite("ManifestJSONValue maximum depth")
struct ManifestJSONValueMaximumDepthTests {
    private func nested(_ depth: Int, _ shape: String) -> String {
        var result = "0"
        for level in 0..<depth {
            if shape == "objects" || (shape == "mixed" && level.isMultiple(of: 2)) {
                result = "{\"x\":" + result + "}"
            } else {
                result = "[" + result + "]"
            }
        }
        return result
    }

    @Test(arguments: ["arrays", "objects", "mixed"])
    func decodeAtLimit(shape: String) {
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"deep":"#
            + nested(126, shape) + "}"
        let result = Result { _ = try VaultExportManifest.decode(Data(input.utf8)) }
        #expect(throws: Never.self) { try result.get() }
    }

    @Test(arguments: ["arrays", "objects", "mixed"])
    func decodeBeyondLimitThrows(shape: String) {
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"deep":"#
            + nested(127, shape) + "}"
        let result = Result { _ = try VaultExportManifest.decode(Data(input.utf8)) }
        if case .failure(VaultKitError.adapterError(let message)) = result {
            #expect(message == "The export manifest is not valid JSON")
        } else {
            Issue.record("Expected invalid JSON adapterError")
        }
    }

    @Test(arguments: ["arrays", "objects", "mixed"])
    func parseAtLimit(shape: String) {
        #expect(throws: Never.self) { _ = try ManifestJSONValue.parse(Data(nested(127, shape).utf8)) }
    }

    @Test(arguments: ["arrays", "objects", "mixed"])
    func parseBeyondLimitThrows(shape: String) {
        #expect(throws: (any Error).self) { _ = try ManifestJSONValue.parse(Data(nested(128, shape).utf8)) }
    }

    @Test(arguments: ["objects", "mixed"])
    func atLimitSurvivesMergeAndSecondDecode(shape: String) {
        let deep = nested(126, shape)
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"deep":"# + deep + "}"
        let expected = #"{"deep":"# + deep + #", "exportedAt":"2023-11-14T22:13:20Z","files":{"other.md":{"sha256":"new"}},"noteCount":1,"version":2}"#
        let expectedBytes = Data(expected.replacingOccurrences(of: ", ", with: ",").utf8)
        let result = Result {
            let manifest = try VaultExportManifest.decode(Data(input.utf8))
            let bytes = manifest.merging(["other.md": .init(sha256: "new", drawerID: nil)],
                                         stampedAt: Date(timeIntervalSince1970: 1_700_000_000)).encoded()
            let reencoded = try VaultExportManifest.decode(bytes).encoded()
            return bytes == expectedBytes && reencoded == expectedBytes
        }
        #expect((try? result.get()) == true)
    }

    @Test func decodeVeryDeepNestingThrows() {
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"deep":"#
            + String(repeating: "[", count: 100_000) + "0"
            + String(repeating: "]", count: 100_000) + "}"
        let result = Result { _ = try VaultExportManifest.decode(Data(input.utf8)) }
        if case .failure(VaultKitError.adapterError(let message)) = result {
            #expect(message == "The export manifest is not valid JSON")
        } else {
            Issue.record("Expected invalid JSON adapterError")
        }
    }
}
