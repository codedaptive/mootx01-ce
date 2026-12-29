import Foundation
import LocusKit
import PersistenceKit

/// Typed input for the one dataset filing sequence owned by GLK.
///
/// A dataset is durable only when its backend table and dataset-handle drawer
/// both exist.  The frame deliberately contains the fixed handle vocabulary;
/// it is not a generic storage or metadata escape hatch.
public struct DatasetFilingFrame: Sendable {
    public let datasetID: UUID
    public let schema: DatasetSchema
    public let rows: [[String: TypedValue]]
    public let columns: [DatasetColumnSummary]
    public let sourceDescription: String
    public let wing: String?
    public let room: String
    public let addedBy: String
    public let sensitivity: AdjectiveSensitivity
    /// Dataset handles are classified by their UDC code only. Facets and
    /// QIDs are not accepted: the lower filing primitive cannot retain them,
    /// so a full anchor here would promise a preservation it cannot deliver.
    public let udcCode: String

    public init(
        datasetID: UUID,
        schema: DatasetSchema,
        rows: [[String: TypedValue]],
        columns: [DatasetColumnSummary],
        sourceDescription: String,
        wing: String? = nil,
        room: String,
        addedBy: String,
        sensitivity: AdjectiveSensitivity = .normal,
        udcCode: String
    ) {
        self.datasetID = datasetID
        self.schema = schema
        self.rows = rows
        self.columns = columns
        self.sourceDescription = sourceDescription
        self.wing = wing
        self.room = room
        self.addedBy = addedBy
        self.sensitivity = sensitivity
        self.udcCode = udcCode
    }
}
