import Foundation
import SubstrateTypes

public struct MatrixRefreshStatus: Sendable, Equatable {
    public var phase: MatrixRefreshPhase = .idle
    public var generation: String?
    public var watermark: HLC = .zero
    public var reason: String?
    public var migrationPhase: String = "complete"
    public var reclaimedBytes: Int64 = 0
    public init() {}
}
