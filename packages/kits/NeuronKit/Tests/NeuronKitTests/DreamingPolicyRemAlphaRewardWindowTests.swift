import Foundation
import Testing
import NeuronKit

@Suite struct DreamingPolicyRemAlphaRewardWindowTests {
    @Test(arguments: [
        (300_000, 1_000_000.0, 999_700.0),
        (30_000, 1_000_000.0, 999_970.0),
        (1_500, 10.0, 8.5),
        (1_500, 1_000_000.25, 999_998.75),
        (0, 42.0, 42.0),
        (0, 1_791_220_950.5007, 1_791_220_950.501),
        (1, 1_791_220_950.5007, 1_791_220_950.5),
    ])
    func remAlphaRewardWindowSinceVectors(tickIntervalMs: Int, now: Double, expected: Double) {
        let since = DreamingPolicy(tickIntervalMs: tickIntervalMs)
            .remAlphaRewardWindowSince(now: Date(timeIntervalSince1970: now))
        #expect(since.timeIntervalSince1970 == expected)
    }

    @Test(arguments: [
        (30_000, 1_080_089_557.541, 1_080_089_527_541),
        (30_000, 1_791_220_950.5, 1_791_220_920_500),
        (300_000, 1_791_220_950.5, 1_791_220_650_500),
        (1, 1_791_220_950.5, 1_791_220_950_499),
        (0, 1_791_220_950.5, 1_791_220_950_500),
        (0, 1_791_220_950.5007, 1_791_220_950_501),
        (0, -0.0007, -1),
        (30_000, .nan, -30_000),
        (30_000, .infinity, 9_223_372_036_854_745_807),
        (30_000, -.infinity, Int64.min),
        (0, 1e17, Int64.max),
        (0, -1e17, Int64.min),
    ])
    func remAlphaRewardWindowSinceMsVectors(tickIntervalMs: Int, now: Double, expected: Int64) {
        let since = DreamingPolicy(tickIntervalMs: tickIntervalMs)
            .remAlphaRewardWindowSinceMs(now: Date(timeIntervalSince1970: now))
        #expect(since == expected)
        #expect(
            DreamingPolicy(tickIntervalMs: tickIntervalMs)
                .remAlphaRewardWindowSince(now: Date(timeIntervalSince1970: now))
                == Date(timeIntervalSince1970: Double(expected) / 1000)
        )
    }
}
