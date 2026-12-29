import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

/// The fields of NeuronKit's `DreamingCycleReport` that the dream receipt
/// reads. The report has no public initializer, so this seam lets a unit test
/// lower a report with known values through `CycleReceipt.receipt(from:...)`.
protocol DreamCycleReportFields {
    var candidatesConsidered: Int { get }
    var proposalsEmitted: [ProposeFrame] { get }
    var dreamedTunnelPairs: [DreamTunnelPair] { get }
    var suppressedDuplicates: Int { get }
    var belowThreshold: Int { get }
}
