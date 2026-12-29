import Foundation
import LocusKit

/// Per-signal estimate from architecture spec §11.3. Carried as
/// metadata: the scheduler exposes it in `SignalReport` and does not
/// budget against it.
public struct ResourceCostEstimate: Sendable, Equatable, Codable {
    public let cpu: Double
    public let memoryBytes: Int64
    public let ioOps: Int64

    public init(cpu: Double, memoryBytes: Int64, ioOps: Int64) {
        self.cpu = cpu
        self.memoryBytes = memoryBytes
        self.ioOps = ioOps
    }

    public static let zero = ResourceCostEstimate(
        cpu: 0, memoryBytes: 0, ioOps: 0)
}
