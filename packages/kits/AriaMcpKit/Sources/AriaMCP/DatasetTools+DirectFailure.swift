// DatasetTools+DirectFailure.swift
// The typed failure the v2 dataset lowers throw.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    // MARK: - Typed v2 lowers

    /// The failure the typed v2 dataset lowers throw.
    enum DirectFailure: Error, Sendable { case datasetUnavailable }
}
