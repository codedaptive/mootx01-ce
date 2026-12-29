import QueueKit

extension DrainClaimGate {
    #if DEBUG
    /// The test seam fired in a gated loop's claim window: after the pass-start
    /// ask and before the claim-site ask. A test binds it with
    /// `$claimWindowForTests.withValue` to act inside that window, such as
    /// closing the gate. A task-local, so parallel tests never see each other's
    /// hook.
    ///
    /// Worker `Task`s copy the task-locals in force when `mountIngestQueue` (or
    /// `BM25RebuildDuty.start`) creates them: bind the hook around the mount for
    /// it to reach the worker. DEBUG only; release builds carry nothing.
    @TaskLocal static var claimWindowForTests: (@Sendable (DrainClaimSite) async -> Void)? = nil
    #endif

    /// The claim-site ask: whether `gate` refuses the claim the loop named by
    /// `site` is about to make. Made immediately before a gated loop's claim
    /// and after its pass-start ask, because the gate can close while the pass
    /// does its lease work. Never call it under a lock or inside a transaction:
    /// it awaits the gate. A nil gate answers false (ungated).
    static func refusesClaim(_ gate: (any QueueClaimGate)?, at site: DrainClaimSite) async -> Bool {
        await openClaimWindow(gate, at: site)
        return await refuses(gate)
    }

    /// Marks the claim window of the loop named by `site`, immediately before
    /// its claim-site ask. Does nothing when `gate` is nil: an ungated loop has
    /// no window. For a gated loop, DEBUG builds await `claimWindowForTests`;
    /// release builds do nothing.
    private static func openClaimWindow(_ gate: (any QueueClaimGate)?, at site: DrainClaimSite) async {
        #if DEBUG
        guard gate != nil else { return }
        await claimWindowForTests?(site)
        #endif
    }
}
