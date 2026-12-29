import Foundation
import Testing
@testable import SubstrateTypes

@Suite("JSON whole number")
struct JSONWholeNumberTests {
    private struct Bounds: Decodable {
        let min: String
        let max: String
    }

    private struct Case: Decodable {
        let label: String
        let text: String
        let range: String
        let expect: String
        let value: String?
    }

    private struct Fixture: Decodable {
        let ranges: [String: Bounds]
        let cases: [Case]
    }

    @Test("conformance vectors")
    func conformanceVectors() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/json_whole_number.json")
            .standardizedFileURL
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        #expect(fixture.cases.count >= 50)
        for entry in fixture.cases {
            let bounds = try #require(fixture.ranges[entry.range], "\(entry.label)")
            let lo = try #require(Int128(bounds.min), "\(entry.label)")
            let hi = try #require(Int128(bounds.max), "\(entry.label)")
            let actual: Result<Int128, JSONWholeNumberError>
            do {
                actual = .success(try JSONWholeNumber.decode(Array(entry.text.utf8), in: lo...hi))
            } catch {
                actual = .failure(error)
            }
            switch entry.expect {
            case "value":
                let value = try #require(entry.value.flatMap(Int128.init), "\(entry.label)")
                #expect(actual == .success(value), "\(entry.label)")
            case "malformed":
                #expect(actual == .failure(.malformed), "\(entry.label)")
            case "exponentTooLarge":
                #expect(actual == .failure(.exponentTooLarge), "\(entry.label)")
            case "fraction":
                #expect(actual == .failure(.fraction), "\(entry.label)")
            case "outOfRange":
                #expect(actual == .failure(.outOfRange), "\(entry.label)")
            default:
                Issue.record("\(entry.label): unknown expectation \(entry.expect)")
            }
        }
    }
}
