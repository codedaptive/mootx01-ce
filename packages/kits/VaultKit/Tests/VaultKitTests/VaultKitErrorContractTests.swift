// The error text is pinned for every case by the shared vector file
// `Fixtures/vault_kit_error_text_vectors.json`, which Rust's `Display` test
// reads too.

import Foundation
import Testing
@testable import VaultKit

@Suite("VaultKit error contract")
struct VaultKitErrorContractTests {
    private struct Fixture: Decodable {
        let schema: Int
        let rows: [Row]
    }
    private struct Row: Decodable {
        let `case`: String
        let ports: [String]
        let args: Args
        let text: String
    }
    private struct Args: Decodable {
        let version: Int?, message: String?, path: String?
        let drawerCount: Int?, reason: String?
    }
    private struct UnknownRow: Error { let name: String }

    private func loadFixture() throws -> Fixture {
        let path = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("Fixtures")
            .appendingPathComponent("vault_kit_error_text_vectors.json")
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: path))
    }

    private func makeError(_ row: Row) throws -> VaultKitError {
        let a = row.args
        switch row.case {
        case "unsupportedFormatVersion": return .unsupportedFormatVersion(try #require(a.version))
        case "adapterError": return .adapterError(try #require(a.message))
        case "seedFileInvalid": return .seedFileInvalid(try #require(a.message))
        case "exportTargetExists": return .exportTargetExists(try #require(a.path))
        case "exportBrickedEstate":
            return .exportBrickedEstate(drawerCount: try #require(a.drawerCount), reason: try #require(a.reason))
        default: throw UnknownRow(name: row.case)
        }
    }

    @Test("Error text matches its shared vector row", arguments: [
        "unsupportedFormatVersion", "adapterError", "seedFileInvalid",
        "exportTargetExists", "exportBrickedEstate",
    ])
    func textMatchesVector(caseName: String) throws {
        let fixture = try loadFixture()
        #expect(fixture.schema == 1)
        let row = try #require(fixture.rows.first { $0.ports.contains("swift") && $0.case == caseName })
        let error = try makeError(row)
        #expect("\(error)" == row.text)
        #expect(String(describing: error) == row.text)
        #expect(error.localizedDescription == row.text)
    }

    @Test("The shared vector has one Swift row for each error case")
    func vectorCoversEveryCase() throws {
        let names = try loadFixture().rows.filter { $0.ports.contains("swift") }.map(\.case)
        #expect(names.sorted() == [
            "adapterError", "exportBrickedEstate", "exportTargetExists",
            "seedFileInvalid", "unsupportedFormatVersion",
        ])
    }

    @Test("Existing cases with equal payloads compare equal", arguments: [
        (VaultKitError.unsupportedFormatVersion(2), VaultKitError.unsupportedFormatVersion(2)),
        (.adapterError("x"), .adapterError("x")),
        (.seedFileInvalid("x"), .seedFileInvalid("x")),
        (.exportTargetExists("/x/export.json"), .exportTargetExists("/x/export.json")),
        (.exportBrickedEstate(drawerCount: 3, reason: "x"),
         .exportBrickedEstate(drawerCount: 3, reason: "x")),
    ])
    func existingEqualPayloadsCompareEqual(error: VaultKitError, same: VaultKitError) {
        #expect(error == same)
    }

    @Test("Existing cases with different payloads compare unequal", arguments: [
        (VaultKitError.unsupportedFormatVersion(2), VaultKitError.unsupportedFormatVersion(3)),
        (.adapterError("x"), .adapterError("y")),
        (.seedFileInvalid("x"), .seedFileInvalid("y")),
        (.exportTargetExists("/x/export.json"), .exportTargetExists("/y/export.json")),
        (.exportBrickedEstate(drawerCount: 3, reason: "x"),
         .exportBrickedEstate(drawerCount: 4, reason: "x")),
        (.exportBrickedEstate(drawerCount: 3, reason: "x"),
         .exportBrickedEstate(drawerCount: 3, reason: "y")),
    ])
    func existingEquality(error: VaultKitError, different: VaultKitError) {
        #expect(error != different)
    }
}
