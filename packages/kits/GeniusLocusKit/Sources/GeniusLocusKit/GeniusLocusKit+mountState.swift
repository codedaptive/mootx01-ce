// GeniusLocusKit+mountState.swift
//
// `mountState(for:)`: an estate's mount lifecycle state.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Return the current mount state for the given estate handle.
    ///
    /// Returns `.mounted` for a freshly opened or provisioned estate, `.quiesced`
    /// after `quiesce(_:)`, `.draining` during a `drain(_:)` call, and nil for a
    /// handle with no mount state (closed, or never issued). It reads
    /// `mountStates`, not the registry: `close` drops the registry entry first,
    /// so during a close this answers `.draining` for a handle that is no
    /// longer open.
    ///
    /// The admin plane reads this to drive the Estates view lifecycle badges.
    ///
    /// - Parameter handle: The estate handle to query.
    /// - Returns: The current `EstateMountState`, or nil if the handle has no
    ///   mount state (`.draining` mid-close, though the handle is not open).
    func mountState(for handle: EstateHandle) -> EstateMountState? {
        mountStates[handle]
    }
}
