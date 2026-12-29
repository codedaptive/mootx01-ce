// MootManager+FDCFacts.swift
//
// The test seam that substitutes the payload builders' FDC facts.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Substitute payload facts before querying in tests, without building the FDC bundle.
    /// Production never calls this internal seam (S-323).
    func useFDCFacts(_ facts: any FDCFacts) {
        fdc = facts
    }
}
