import GeniusLocusKit
@testable import AriaMCP

/// The pinned base instant. Its fraction is deliberate: a fractional instant must
/// floor to whole seconds, not round up.
private let proposeClockEpoch = "2023-11-14T22:13:20.999Z"

/// The dispatcher under test, on the public lane with server identity "user".
/// That string names the host only: the public lane never acts as the user, so a
/// `moot_review_tunnel` reject through it is an objection, and the pair can be
/// re-proposed. A test that needs the user verdict, which withdraws the pair
/// permanently, runs it under a context carrying `AriaV2TrustedUser`.
/// The dispatcher is pinned through MOOT_BENCH_EPOCH_NOW (BenchClock) at
/// `proposeClockEpoch`; each dispatch reads one call index, so the first dispatch
/// stamps the base instant and each later one reads the next whole second.
package func makeProposeDispatcher(_ kit: GeniusLocusKit, _ handle: EstateHandle) -> ToolDispatcher {
    ToolDispatcher(kit: kit, handle: handle, serverIdentity: "user",
                   environment: [BenchClock.envKey: proposeClockEpoch])
}
