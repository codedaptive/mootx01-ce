import Synchronization
import SubstrateTypes

// MARK: - ShareStampClock
//
// The HLC generator that stamps one spool value's shares. The share stream is
// one HLC-ordered sequence, drained in submittedAt order (QUEUEKIT_SPEC I-4),
// but it has one generator per spool value, not one in all: the extension
// builds a spool per share and the host builds its own. SUBSTRATETYPES_SPEC
// I-28 asks for one generator per sequence; since each spool value has its
// own, the seed orders stamps across them: under the spool directory's lock,
// enqueue feeds the newest pending submittedAt into this clock first, so every
// stamp sorts after every pending one across spool values and processes.
//
// The generator sits behind a Mutex so the clock is Sendable without
// @unchecked: ShareInboxSpool is a Sendable struct and holds the clock in a
// `let`, so every copy of a spool value shares this one generator.

final class ShareStampClock: Sendable {

    private let state: Mutex<HLCGenerator>

    init(generator: HLCGenerator) {
        state = Mutex(generator)
    }

    /// The next stamp at wall time `now`. A non-nil `seed` (the newest stamp
    /// already spooled) is taken in through `receive` first, so the stamp sorts
    /// after it. Throws only `HLCError`; on a throw the generator is unchanged,
    /// because the work is done on a copy that replaces it only when both steps
    /// succeed.
    func stamp(seed: HLC?, now: Int64) throws -> HLC {
        try state.withLock { generator in
            var copy = generator
            if let seed {
                _ = try copy.receive(remote: seed, now: now)
            }
            let stamp = try copy.send(now: now)
            generator = copy
            return stamp
        }
    }

    /// The generator's last stamp.
    var current: HLC {
        state.withLock { $0.currentTime() }
    }
}
