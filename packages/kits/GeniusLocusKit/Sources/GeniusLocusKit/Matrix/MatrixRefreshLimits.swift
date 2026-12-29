import Foundation

/// Explicit admission limits, not environment variables. A refused refresh
/// retains the last serving generation and surfaces a deferred reason.
public struct MatrixRefreshLimits: Sendable, Equatable {
    public var auditEvents: Int
    public var cells: Int
    public var sourceRows: Int
    public init(auditEvents: Int = 1_000_000, cells: Int = 1_000_000, sourceRows: Int = 1_000_000) {
        self.auditEvents = max(1, auditEvents); self.cells = max(1, cells); self.sourceRows = max(1, sourceRows)
    }
}
