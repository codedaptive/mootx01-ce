import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

// MARK: - Anomaly sweep constants

public extension GeniusLocusKit {

    /// Minimum drawers per container to run the z-score computation (§11.18).
    ///
    /// Below this threshold, the standard deviation is either zero or
    /// statistically unstable. All drawers in under-threshold containers
    /// have bit 26 cleared — not anomalous by definition.
    static let anomalySweepMinRoomSize: Int = 3

    /// Default z-score threshold for the negative-cohesion anomaly gate (§11.18).
    ///
    /// A drawer is flagged anomalous when its cohesion z-score ≤ −threshold.
    /// Default 2.0 balances sensitivity (catches ~2σ below-mean drawers)
    /// against false-positive rate (~2.3% under a normal distribution).
    static let anomalySweepDefaultThreshold: Float32 = 2.0
}
