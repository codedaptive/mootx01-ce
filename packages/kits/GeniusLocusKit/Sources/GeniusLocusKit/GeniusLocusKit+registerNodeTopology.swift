// GeniusLocusKit+registerNodeTopology.swift
//
// Registering an estate's node topology provider.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {

    /// Register a `GLKNodeTopologyProvider` for the given estate handle.
    ///
    /// The provider gives GLK access to the host's parent-child node tree for the
    /// `.nodeTreeNative` recall mode and for the structural lens path. When a
    /// provider is registered, `recallTunnels(_:wing:)` calls
    /// `provider.treeEdges(scope: nil)` EXACTLY ONCE at the start of each call
    /// (G1 — read-once-and-freeze) and unions the frozen containment edges with the
    /// estate's stored tunnel edges before returning. The provider is never called
    /// again during that recall; determinism does not depend on provider stability
    /// after the freeze point.
    ///
    /// Topology boundary invariant (G4, SPEC invariant I-G4): the provider exposes
    /// exactly three methods (parentID / childIDs / treeEdges) and NO content
    /// accessor. Any node-content need routes through CorpusKit. This seam will
    /// never be widened.
    ///
    /// Async/sync asymmetry (G3, sanctioned): this seam is async. Conformance
    /// compares edge output, not call shape, following the NeuronKit
    /// policy-store precedent.
    ///
    /// Re-registering replaces the existing entry for the handle. There is no
    /// nil-pass API: to remove a provider, close the estate and re-open it
    /// without re-registering. When no provider is registered, `recallTunnels`
    /// returns only stored tunnels.
    ///
    /// - Parameters:
    ///   - provider: The host-side topology adapter.
    ///   - handle:   The estate to associate this topology with. Must be open.
    func registerNodeTopology(_ provider: any GLKNodeTopologyProvider, for handle: EstateHandle) {
        nodeTopologyProviders[handle] = provider
    }
}
