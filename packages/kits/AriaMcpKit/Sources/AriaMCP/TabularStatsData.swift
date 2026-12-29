import AriaMCPWire
import Foundation

/// A typed S6 dataset stats result.
public struct TabularStatsData: Sendable {
    public let datasetID: String
    public let datasetName: String
    public let totalRows: Int
    public let totalColumns: Int
    public let columns: [TabularColumnStats]

    public init(datasetID: String, datasetName: String,
                totalRows: Int, totalColumns: Int,
                columns: [TabularColumnStats]) {
        self.datasetID = datasetID; self.datasetName = datasetName
        self.totalRows = totalRows; self.totalColumns = totalColumns
        self.columns = columns
    }
}
