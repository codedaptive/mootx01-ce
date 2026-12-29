// Pins Double.clampedInt, the trap-free narrowing used for untrusted metric sample values.
// Rust twins (R-14): fallbackCommunityCountVectors pairs with `fallback_community_count_vectors` in
// rust/src/manager/moot_manager_graph_payload/fallback_communities_tests.rs; serverCountVectors pairs with `server_count_vectors` in
// rust/src/manager/moot_manager_server_payload/server_count_tests.rs; both ports give the same outputs as Rust for these values.
import Testing
@testable import MootManager

@Suite struct DoubleClampedIntTests {
    // community.assignment count: rounded half away from zero, then clamped to 0...10_000.
    @Test(arguments: [
        (Double.nan, 0),
        (Double.infinity, 10_000),
        (-Double.infinity, 0),
        (1e20, 10_000),
        (2.5, 3),
        (2.4, 2),
        (-3.0, 0),
        (9_999.5, 10_000),
        (10_000.4, 10_000),
    ] as [(Double, Int)])
    func fallbackCommunityCountVectors(value: Double, expected: Int) {
        #expect(value.clampedInt(rounding: .toNearestOrAwayFromZero, in: 0...10_000) == expected)
    }

    // server.rpc_count / server.connections: truncated toward zero, saturating at the Int64 bounds.
    @Test(arguments: [
        (Double.nan, 0),
        (Double.infinity, 9_223_372_036_854_775_807),
        (-Double.infinity, -9_223_372_036_854_775_808),
        (1e20, 9_223_372_036_854_775_807),
        (-1e20, -9_223_372_036_854_775_808),
        (42.9, 42),
        (-42.9, -42),
        (9_223_372_036_854_775_808.0, 9_223_372_036_854_775_807),
        (9_223_372_036_854_774_784.0, 9_223_372_036_854_774_784),
    ] as [(Double, Int)])
    func serverCountVectors(value: Double, expected: Int) {
        #expect(value.clampedInt(rounding: .towardZero, in: Int.min...Int.max) == expected)
    }
}
