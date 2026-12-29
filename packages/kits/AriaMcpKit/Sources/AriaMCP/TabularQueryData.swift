import AriaMCPWire
import Foundation

/// A typed S6 dataset query result.
public struct TabularQueryData: Sendable {
    public let datasetID: String
    public let datasetName: String
    /// Number of rows returned in this reply.
    public let returned: Int
    /// Total matching rows before the limit; nil when computing it would
    /// require a separate full scan (never silently paid per §8.10).
    public let total: Int?
    public let limit: Int
    public let orderColumn: String
    public let orderDirection: String
    public let columns: [String]
    /// Rows in caller order. Each element is one column value (nil = NULL).
    /// Values must already be in the `columns` order.
    public let rows: [[TabularCellValue?]]

    public init(datasetID: String, datasetName: String, returned: Int,
                total: Int? = nil, limit: Int,
                orderColumn: String, orderDirection: String,
                columns: [String], rows: [[TabularCellValue?]]) {
        self.datasetID = datasetID; self.datasetName = datasetName
        self.returned = returned; self.total = total; self.limit = limit
        self.orderColumn = orderColumn; self.orderDirection = orderDirection
        self.columns = columns; self.rows = rows
    }
}
