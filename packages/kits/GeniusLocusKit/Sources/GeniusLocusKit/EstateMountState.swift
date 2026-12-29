import Foundation

// EstateMountState.swift — the per-estate mount lifecycle state
// (provisioning overview: EstateProvisionParams.swift).

// MARK: - EstateMountState

/// The lifecycle state of a provisioned estate as visible through GLK.
///
/// The admin plane reads this state to drive the Estates view in the
/// moot-mgr GUI (GENIUSLOCUSKIT_SPEC § PROVISION, EstateMountState). GLK tracks this state per handle in the
/// `mountStates` registry on the actor.
///
/// State transitions:
///   mounted  ─── quiesce() ──→  quiesced
///   quiesced ─── drain()   ──→  draining
///   draining  (auto-transitions to quiesced once in-flight work is done)
///   quiesced ─── close()   ──→  unmounted  (registry entry removed)
///   mounted  ─── close()   ──→  unmounted  (registry entry removed)
///   any open ─── destroy() ──→  (estate closed and backing stores torn down)
///
/// `unmounted` is a terminal state tracked only for a brief window — the
/// handle is invalid and will not resolve in the registry. Callers that
/// hold a stale handle see `GeniusLocusKitError.estateNotOpen`.
public enum EstateMountState: String, Sendable, Equatable {
    /// The estate is open and accepting new work. This is the state after
    /// a successful `open` or `provision` call.
    case mounted = "mounted"
    /// The estate is open but no new work is accepted. In-flight work already
    /// dispatched continues to completion. Calling verb methods on a quiesced
    /// estate raises `GeniusLocusKitError.estateQuiesced`.
    case quiesced = "quiesced"
    /// The estate is completing in-flight work after a `drain` request.
    /// GLK transitions to `.quiesced` automatically once the queue drains.
    /// Synchronous: drain waits for the scheduler's queue to empty if one
    /// exists, then transitions to quiesced.
    case draining = "draining"
    /// The estate has been closed. `close` does not store this state: it drops
    /// the registry entry, sets `.draining` with no await between, and later
    /// drops the mount state, after which `mountState(for:)` answers nil.
    case unmounted = "unmounted"
}
