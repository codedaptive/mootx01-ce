import AriaMCPWire

import Foundation

/// Where a projected tool comes from. The v2 selected catalog and the `memory`
/// adapter tool both carry `.interface`; the other cases name tools from other
/// producers.
public enum ToolProvenance: Sendable, Equatable {
    /// An AI-client interface tool: the provenance of every operation in the
    /// v2 selected catalog (the descriptor default) and of the `memory` adapter.
    case interface
    /// A federation-surface tool that sits above the interface tier. No
    /// source in this kit assigns it; `moot_federated_recall` is projected from
    /// the catalog as `.interface`.
    case federation
    /// A CognitionKit behaviour-recipe tool. No source in this kit assigns it;
    /// the catalog's recipe and lens operations are projected as `.interface`.
    case recipe
    /// A VaultKit control-surface tool. No source in this kit assigns it;
    /// the catalog's vault operations are projected as `.interface`.
    case vault
    /// A community-contract tool (`moot_community_*` namespace).
    /// These tools are dispatched through CommunityToolHandler rather than
    /// through ToolDispatcher; no GeniusLocusKit actor is required.
    case community
    /// A tool supplied by an authenticated product attached to the resident
    /// daemon. Product tools are never present on the ordinary HTTP lane.
    case product
}
