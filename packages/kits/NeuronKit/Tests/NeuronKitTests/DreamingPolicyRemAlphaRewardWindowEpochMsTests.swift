import Testing
import NeuronKit

@Suite struct DreamingPolicyRemAlphaRewardWindowEpochMsTests {
    @Test(arguments: [
        (30_000, 1_080_089_557_541, 1_080_089_527_541),
        (300_000, 1_080_089_557_541, 1_080_089_257_541),
        (0, 1_080_089_557_541, 1_080_089_557_541),
        (30_000, 1_791_220_950_500, 1_791_220_920_500),
        (30_000, 0, -30_000),
        (30_000, Int64.min + 10, Int64.min),
        (-5, Int64.max - 1, Int64.max),
    ])
    func remAlphaRewardWindowSinceEpochMsVectors(tickIntervalMs: Int, now: Int64, expected: Int64) {
        #expect(DreamingPolicy(tickIntervalMs: tickIntervalMs).remAlphaRewardWindowSinceMs(nowEpochMs: now) == expected)
    }
}
