// GeniusLocusKit+setEncoderComputeUnits.swift
//
// The compute unit each encoder lane asks for.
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

extension GeniusLocusKit {

    /// The product installs the compute unit each encoder lane asks for
    /// (`EncoderComputeUnits.read(settingsDirectory:)`) before opening
    /// estates; encoders built afterwards load on those units.
    public func setEncoderComputeUnits(_ units: EncoderComputeUnits) {
        encoderComputeUnits = units
    }
}
