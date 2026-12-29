// AriaV2GeniusLocusRecallLensAuthority.swift — the direct lower-kit recall authority: stored properties and init.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Concrete direct lower-kit authority.  It
/// calls CognitionKit's recall engine itself; it never invokes a v1 dispatcher
/// or consumes a rendered response.  An operation is admitted only after its
/// existing renderer has been separated into an equivalent typed result projection.
public struct AriaV2GeniusLocusRecallLensAuthority: AriaV2RecallLensAuthority {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    /// Server-owned policy narrowed in addition to request filters. Public-v2
    /// calls leave this nil; the stable provider supplies its verified frame.
    public let authorizationFilter: LocusKit.Filter?
    /// The request instant, read once by the constructing surface (the
    /// dispatch bench clock, or the first-party executor's call clock) and
    /// passed to every CognitionKit recipe the authority runs, to GeniusLocusKit's
    /// `vagueRecall`, and to the withheld-count recall each recall operation runs.
    public let now: Date
    /// Server-side render bounds, settings-built by the dispatcher or injected,
    /// read by the distilled recall recipe.
    public let referenceExpansionLimits: ReferenceExpansionLimits
    /// Creates the authority with the constructing surface's request instant and
    /// resolved reference-expansion bounds (settings-built or injected).
    /// Both values are required and passed to `DistilledRecall.Input` for distilled recall.
    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        authorizationFilter: LocusKit.Filter? = nil,
        now: Date,
        referenceExpansionLimits: ReferenceExpansionLimits
    ) {
        self.kit = kit
        self.handle = handle
        self.authorizationFilter = authorizationFilter
        self.now = now
        self.referenceExpansionLimits = referenceExpansionLimits
    }
}
