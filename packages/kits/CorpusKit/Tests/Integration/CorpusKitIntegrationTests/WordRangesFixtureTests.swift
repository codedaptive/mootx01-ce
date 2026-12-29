import Foundation
import Testing
@testable import CorpusKit

@Suite struct WordRangesFixtureTests {
    private struct Fixture: Decodable {
        struct Case: Decodable {
            let name: String
            let content: String
            struct Span: Decodable {
                let start: Int
                let end: Int
                let text: String
            }
            let words: [String]
            let ranges: [[Int]]
            let spans: [Span]?
        }
        let unit: String
        let cases: [Case]
    }

    private func loadFixture() throws -> Fixture {
        let url = try #require(Bundle.module.url(
            forResource: "word_range_vectors",
            withExtension: "json",
            subdirectory: "SharedVectors"
        ))
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    }

    @Test func wordsMatchFixtureCrossPort() throws {
        let fixture = try loadFixture()
        #expect(fixture.cases.count == 14)
        #expect(Array(fixture.unit.utf8) == Array("utf8_byte_offsets".utf8))
        for item in fixture.cases {
            #expect(Spanner.words(item.content).map { Array($0.utf8) } == item.words.map { Array($0.utf8) }, "\(item.name)")
        }
    }

    @Test func wordRangesMatchFixtureCrossPort() throws {
        for item in try loadFixture().cases {
            let ranges = Spanner.wordRanges(item.content)
            #expect(ranges.map { [$0.lowerBound, $0.upperBound] } == item.ranges, "\(item.name)")
        }
    }

    @Test func wordRangesReproduceWordsCrossPort() throws {
        let cases = try loadFixture().cases
        let inputs = cases.map { ($0.name, $0.content, $0.words) }
            + [("joined", cases.map(\.content).joined(separator: " "), cases.flatMap(\.words))]
        for (name, content, words) in inputs {
            let ranges = Spanner.wordRanges(content)
            #expect(ranges.count == words.count, "\(name)")
            #expect(ranges.count == Spanner.words(content).count, "\(name)")
            var previousEnd = 0
            for (index, range) in ranges.enumerated() {
                try #require(range.lowerBound >= previousEnd && range.upperBound <= content.utf8.count, "\(name)")
                let start = content.utf8.index(content.utf8.startIndex, offsetBy: range.lowerBound)
                let end = content.utf8.index(content.utf8.startIndex, offsetBy: range.upperBound)
                try #require(start.samePosition(in: content.unicodeScalars) != nil, "\(name)")
                try #require(end.samePosition(in: content.unicodeScalars) != nil, "\(name)")
                try #require(index < words.count, "\(name)")
                let slice = String(decoding: content.utf8[start..<end], as: UTF8.self)
                #expect(Spanner.words(slice).map { Array($0.utf8) } == [Array(words[index].utf8)], "\(name)")
                previousEnd = range.upperBound
            }
        }
    }

    @Test func wordRangesSliceVerbatimSpanCrossPort() throws {
        for item in try loadFixture().cases {
            let ranges = Spanner.wordRanges(item.content)
            for span in item.spans ?? [] {
                try #require(span.start >= 0 && span.start < span.end && span.end <= ranges.count, "\(item.name)")
                let lower = ranges[span.start].lowerBound
                let upper = ranges[span.end - 1].upperBound
                try #require(lower >= 0 && lower <= upper && upper <= item.content.utf8.count, "\(item.name)")
                let start = item.content.utf8.index(item.content.utf8.startIndex, offsetBy: lower)
                let end = item.content.utf8.index(item.content.utf8.startIndex, offsetBy: upper)
                #expect(Array(item.content.utf8[start..<end]) == Array(span.text.utf8), "\(item.name)")
            }
        }
    }
}
