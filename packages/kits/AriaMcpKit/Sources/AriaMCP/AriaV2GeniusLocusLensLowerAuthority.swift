// AriaV2GeniusLocusLensLowerAuthority.swift — the CognitionKit lens adapter: stored properties and init.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Source-faithful adapter over CognitionKit's recipe entry points.  Every
/// branch receives typed engine values and projects them directly into the
/// lens data shape.
public struct AriaV2GeniusLocusLensLowerAuthority: AriaV2LensLowerAuthority {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }
}
