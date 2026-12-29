import Foundation

extension GeniusLocusKit {

    /// Refuse a read on a quiesced or draining estate, without bumping the
    /// recall generation.
    ///
    /// The read half of `requireMounted(_:verb:)`, and the Swift twin of Rust
    /// `estate_for_verb`'s mount check: reads that must refuse a quiesced
    /// estate call this, so they never invalidate a cached recall fetch.
    ///
    /// A handle in `.mounted` or `.unmounted`, or with no entry in
    /// `mountStates`, passes: `.unmounted` and unmapped handles are left to
    /// `estate(for:)`, which reports a stale handle as `estateNotOpen`.
    ///
    /// - Parameter handle: The estate handle being addressed.
    /// - Throws: `GeniusLocusKitError.estateQuiesced` if the estate is quiesced or draining.
    internal func requireMountedForRead(_ handle: EstateHandle) throws {
        switch mountStates[handle] {
        case .quiesced, .draining:
            throw GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)
        case .mounted, .unmounted, .none:
            break
        }
    }
}
