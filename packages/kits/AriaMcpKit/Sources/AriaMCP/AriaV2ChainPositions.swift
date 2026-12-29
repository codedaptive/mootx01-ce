/// Position namespace for the ARIA v2 call chain.
///
/// Transform, ingress, and egress positions are independent ordinals: a
/// transform position of 10, an ingress position of 10, and an egress position
/// of 10 are all unrelated. Position 1 on the egress chain is the exit-gate
/// slot, reserved for HammerGuard. The slot-reservation test in
/// `AriaV2ChainAdoptionTests` proves the slot semantics.
enum AriaV2ChainPositions {

    // MARK: Transform

    /// Transform position 1: used by the mode concern to strip the `mode` global
    /// modifier and inject the sticky recall `answer` arg before decode.
    ///
    /// The transform phase runs before `AriaSurfaceDecoder` so a hook can remove
    /// or add a key before the strict decoder sees the arguments. The mode concern
    /// occupies this position in production via `ariaV2PreDecodeRegistrations`.
    static let transformReserved: Int = 1

    // MARK: Ingress (record phase)

    /// Mode concern reads the pending declaration at ingress position 5, before
    /// coaching at position 10 clears it.
    ///
    /// Returns the `unknownHint` text as per-concern ingress state so the mode
    /// egress hook at position 20 can append the hint without re-reading actor state.
    static let ingressMode: Int = 5

    /// Session-accounting concern (`recordCall`) runs at ingress position 10.
    ///
    /// The ingress (record) phase runs after decode and after the frozen-mutation
    /// guard. Counting runs here because a refused or decode-failed call is not
    /// a call. The transform phase runs before decode and must not advance the
    /// counter.
    static let ingressCoaching: Int = 10

    // MARK: Egress

    /// Egress position 1 is the exit-gate slot, reserved for HammerGuard.
    ///
    /// Nothing registers here in production today. The slot-reservation test in
    /// `AriaV2ChainAdoptionTests` proves the slot semantics: a gate at position 1
    /// alongside the production registrations runs before coaching and, when it
    /// fires, coaching never runs.
    static let egressGateReserved: Int = 1

    /// Coaching hint and periodic-block transform run at egress position 10.
    static let egressCoaching: Int = 10

    /// Mode hint egress runs at position 20, after the coaching hint at position 10.
    ///
    /// Appends an `unknownHint` line when the transform phase parsed a mode
    /// declaration whose name or variant is not recognised. Recognised modes
    /// (e.g. `Recall=Auto`) produce no hint here.
    static let egressMode: Int = 20
}
