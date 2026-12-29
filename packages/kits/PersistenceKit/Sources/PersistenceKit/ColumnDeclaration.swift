// ColumnDeclaration.swift
//
// One column of a table declaration.

import Foundation

public struct ColumnDeclaration: Sendable {
    public let name: String
    public let type: ColumnType
    public let nullable: Bool
    public let defaultValue: TypedValue?
    /// Semantic role for temporal filtering. nil means the column
    /// has no special role in the as-of filter.
    public let role: ColumnRole?

    public init(
        name: String,
        type: ColumnType,
        nullable: Bool = false,
        defaultValue: TypedValue? = nil,
        role: ColumnRole? = nil
    ) {
        self.name = name
        self.type = type
        self.nullable = nullable
        self.defaultValue = defaultValue
        self.role = role
    }
}
