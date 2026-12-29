import PersistenceKit

/// A fresh local row whose outbound entry orders its table's observer work.
public struct FederationDrainMarker: Sendable {
    /// The manifest-declared application table to mark.
    public let table: String
    /// The column containing the marker's UUID primary key.
    public let primaryKeyColumn: String
    /// A complete row that the table's outbound path will ship.
    public let row: [String: TypedValue]

    /// Creates a marker. Use a fresh UUID that nothing else uses during the wait.
    public init(table: String, primaryKeyColumn: String = "id", row: [String: TypedValue]) {
        self.table = table
        self.primaryKeyColumn = primaryKeyColumn
        self.row = row
    }
}
