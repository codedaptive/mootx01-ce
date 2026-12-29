import Foundation
import LocusKit
import PersistenceKit
import Testing
@testable import GeniusLocusKit

@Test
func recallTraceJobPayloadBytes() throws {
    let instant = try #require(ISO8601.date(from: "2024-03-05T06:26:40.250Z"))
    let item = RecallTraceItem(
        id: "00000000-0000-4000-8000-000000000001", target: "drawer-1", recalledAt: instant,
        score: 0.5, operationalBitmap: 0, door: "test-door", composition: nil, laneRanks: "{\"locus\":1}")
    let bytes = try encodeRecallQueuePayload(RecallTraceJob(items: [item], recalledAt: instant))
    #expect(String(decoding: bytes, as: UTF8.self) == #"{"recalled_at_millis":1709620000250,"rows":[{"composition":null,"door":"test-door","id":"00000000-0000-4000-8000-000000000001","lane_ranks":"{\"locus\":1}","operational_bitmap":0,"recalled_at":"2024-03-05T06:26:40.250Z","score":0.5,"target":"drawer-1"}]}"#)
}
