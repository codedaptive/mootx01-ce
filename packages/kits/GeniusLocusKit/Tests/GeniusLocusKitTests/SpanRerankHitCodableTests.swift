import Foundation
import Testing
@testable import GeniusLocusKit

@Suite("SpanRerankHit Codable")
struct SpanRerankHitCodableTests {
    @Test("individual hits round trip")
    func individualHitsRoundTrip() throws {
        let hits = [
            SpanRerankHit(
                itemID: "first", bestSpanIndex: 3, bestSpanStart: 4, bestSpanEnd: 9,
                cosine: 0.5, bm25Rank: 2, contentVersion: "v1"
            ),
            SpanRerankHit(
                itemID: "second", bestSpanIndex: .max, bestSpanStart: 12, bestSpanEnd: 31,
                cosine: -0.75, bm25Rank: 1_000_000, contentVersion: "v2"
            ),
            SpanRerankHit(
                itemID: "third", bestSpanIndex: 0, bestSpanStart: 0, bestSpanEnd: 1,
                cosine: 0, bm25Rank: 7
            )
        ]
        for hit in hits {
            let data = try JSONEncoder().encode(hit)
            #expect(try JSONDecoder().decode(SpanRerankHit.self, from: data) == hit)
        }
        #expect(hits[2].contentVersion == "")
    }

    @Test("arrays of hits round trip")
    func arraysOfHitsRoundTrip() throws {
        let hits = [
            SpanRerankHit(
                itemID: "alpha", bestSpanIndex: 1, bestSpanStart: 2, bestSpanEnd: 8,
                cosine: 0.25, bm25Rank: 3, contentVersion: "v1"
            ),
            SpanRerankHit(
                itemID: "beta", bestSpanIndex: 6, bestSpanStart: 10, bestSpanEnd: 15,
                cosine: -0.5, bm25Rank: 9
            )
        ]
        let data = try JSONEncoder().encode(hits)
        #expect(try JSONDecoder().decode([SpanRerankHit].self, from: data) == hits)
    }

    @Test("decodes each synthesized key")
    func decodesEachSynthesizedKey() throws {
        let json = #"{"itemID":"a","bestSpanIndex":3,"bestSpanStart":4,"bestSpanEnd":9,"cosine":0.5,"bm25Rank":2,"contentVersion":"v1"}"#
        let hit = try JSONDecoder().decode(SpanRerankHit.self, from: Data(json.utf8))
        #expect(hit.itemID == "a")
        #expect(hit.bestSpanIndex == 3)
        #expect(hit.bestSpanStart == 4)
        #expect(hit.bestSpanEnd == 9)
        #expect(hit.cosine == 0.5)
        #expect(hit.bm25Rank == 2)
        #expect(hit.contentVersion == "v1")
    }

    @Test("default encoder rejects NaN cosine")
    func defaultEncoderRejectsNaN() {
        let hit = SpanRerankHit(
            itemID: "nan-item", bestSpanIndex: 5, bestSpanStart: 7, bestSpanEnd: 13,
            cosine: .nan, bm25Rank: 11, contentVersion: "nan-version"
        )
        #expect(throws: EncodingError.self) {
            try JSONEncoder().encode(hit)
        }
    }

    @Test("configured float strategy round trips NaN cosine")
    func configuredFloatStrategyRoundTripsNaN() throws {
        let hit = SpanRerankHit(
            itemID: "nan-item", bestSpanIndex: 5, bestSpanStart: 7, bestSpanEnd: 13,
            cosine: .nan, bm25Rank: 11, contentVersion: "nan-version"
        )
        let encoder = JSONEncoder()
        encoder.nonConformingFloatEncodingStrategy = .convertToString(
            positiveInfinity: "+inf", negativeInfinity: "-inf", nan: "nan"
        )
        let decoder = JSONDecoder()
        decoder.nonConformingFloatDecodingStrategy = .convertFromString(
            positiveInfinity: "+inf", negativeInfinity: "-inf", nan: "nan"
        )
        let decoded = try decoder.decode(SpanRerankHit.self, from: encoder.encode(hit))
        #expect(decoded.cosine.isNaN)
        #expect(decoded.itemID == "nan-item")
        #expect(decoded.bestSpanIndex == 5)
        #expect(decoded.bestSpanStart == 7)
        #expect(decoded.bestSpanEnd == 13)
        #expect(decoded.bm25Rank == 11)
        #expect(decoded.contentVersion == "nan-version")
    }
}
