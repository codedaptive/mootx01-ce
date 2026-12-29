// MatchTests.swift
//
// swift-testing suite for Match ordering (distance ascending, ties broken
// by index ascending) and the Codable JSON round trip. Peer to
// EngramLibTests.swift, which covers the API functions.

import Foundation
import Testing
@testable import EngramLib

@Suite("Match ordering")
struct MatchTests {

    @Test("Match JSON round trip keeps index and distance")
    func matchCodableRoundTrip() throws {
        let original = Match(index: 42, distance: 7)
        let encoder = JSONEncoder()
        encoder.outputFormatting = .sortedKeys
        let data = try encoder.encode(original)
        let json = try #require(String(data: data, encoding: .utf8))
        #expect(json.contains("\"index\":42"))
        #expect(json.contains("\"distance\":7"))
        #expect(try JSONDecoder().decode(Match.self, from: data) == original)
    }

    @Test("Match sorts by distance then index")
    func matchOrdering() {
        let m1 = Match(index: 5, distance: 3)
        let m2 = Match(index: 1, distance: 3)
        let m3 = Match(index: 0, distance: 2)
        #expect(m3 < m2)
        #expect(m2 < m1)
        let sorted = [m1, m2, m3].sorted()
        #expect(sorted.map { $0.index } == [0, 1, 5])
    }
}
