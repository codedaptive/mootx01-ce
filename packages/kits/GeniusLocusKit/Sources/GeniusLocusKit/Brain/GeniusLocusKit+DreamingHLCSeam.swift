// The dreaming HLC test seam: lets a test put an estate's dreaming queue
// generator at a chosen position, such as the top of its range, which a real
// clock never reaches.

import SubstrateTypes

extension GeniusLocusKit {
    /// Test seam: mounts the estate's dreaming queue, then replaces its HLC
    /// generator with `generator`, so the next dreaming or duty enqueue stamps
    /// from it. A handle not in the registry (closed, never opened on this
    /// kit, or mid-close) returns without mounting or storing anything and
    /// without throwing, as the Rust seam does; it still throws when the
    /// queue cannot be mounted for an open estate, and with `estateNotOpen`
    /// when a close (or a close and reopen) lands while the queue is being
    /// opened. A close, or a close and reopen, that lands later in the mount
    /// (during a durable queue's claim reclaim, after the cache is set) lets
    /// the mount return; the second check, of the registry and of the open's
    /// generation read before the mount (`isStillOpen`), catches it and the
    /// seam returns without storing the generator, so none outlives the
    /// estate or lands on a later open of it.
    internal func setDreamingHLCForTesting(_ generator: HLCGenerator, for handle: EstateHandle) async throws {
        guard registry[handle] != nil else { return }
        let openGeneration = derivedRebuildGenerations[handle]
        _ = try await ensureDreamingQueue(for: handle)
        guard isStillOpen(handle, since: openGeneration) else { return }
        dreamingHLCs[handle] = generator
    }
}
