
import Foundation
import LocusKit
import SubstrateTypes

/// One answer of the duty census: the debt it reported and the instant it
/// reported it (the `now` the duty queue passed).
struct DutyCensusReading: Sendable, Equatable {
    let count: Int
    let at: Date
}
