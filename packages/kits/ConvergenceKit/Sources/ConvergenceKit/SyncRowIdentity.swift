import Foundation
import PersistenceKit

/// The transport UUID identifies a row; the payload retains the table's PK type.
public enum SyncRowIdentity {
    public static func primaryKey(_ supplied: TypedValue?, rowKey: UUID) throws -> TypedValue {
        guard let supplied else { return .uuid(rowKey) } // Legacy sparse records.
        let matches: Bool
        switch supplied {
        case .uuid(let value): matches = value == rowKey
        case .text(let value):
            matches = !value.isEmpty && RowKeyDerivation.deterministicRowKey(from: value) == rowKey
        default: matches = false
        }
        guard matches else { throw SyncError.transportFailure(detail: "payload primary key disagrees with transport row key") }
        return supplied
    }

    /// Find a payload-bearing row by UUID spelling or its non-UUID TEXT primary key.
    /// UUID-like payload text keeps the same three-member predicate as a tombstone.
    public static func predicate(
        table: String, column: String, rowKey: UUID, primaryKey: TypedValue
    ) -> StoragePredicate {
        var members: [TypedValue] = [
            .uuid(rowKey), .text(rowKey.uuidString), .text(rowKey.uuidString.lowercased())
        ]
        if case .text(let text) = primaryKey, RowKeyDerivation.uuid(fromText: text) == nil {
            members.append(primaryKey)
        }
        return .in(Column(table: table, name: column), members)
    }

    /// Body-free tombstones must find UUID columns and either port's UUID text spelling.
    public static func predicate(table: String, column: String, rowKey: UUID) -> StoragePredicate {
        .in(Column(table: table, name: column),
            [.uuid(rowKey), .text(rowKey.uuidString), .text(rowKey.uuidString.lowercased())])
    }
}
