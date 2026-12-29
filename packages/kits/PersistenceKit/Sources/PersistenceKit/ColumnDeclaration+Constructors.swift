// ColumnDeclaration+Constructors.swift
//
// Convenience constructors for column declarations.

import Foundation

public extension ColumnDeclaration {
    static func uuid(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .uuid, nullable: nullable)
    }

    static func bitmap(_ name: String, nullable: Bool = false, default: Int64 = 0) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .bitmap, nullable: nullable, defaultValue: .bitmap(`default`))
    }

    static func text(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .text, nullable: nullable)
    }

    static func timestamp(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .timestamp, nullable: nullable)
    }

    static func int(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .int, nullable: nullable)
    }

    static func float(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .float, nullable: nullable)
    }

    static func bool(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .bool, nullable: nullable)
    }

    static func blob(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .blob, nullable: nullable)
    }

    static func json(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .json, nullable: nullable)
    }

    static func hlc(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .hlc, nullable: nullable)
    }

    /// HLC column tagged as the row-creation timestamp for
    /// as-of temporal filtering.
    static func createdHlc(_ name: String) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .hlc, nullable: false, role: .createdHlc)
    }

    /// HLC column tagged as the row-tombstone timestamp for
    /// as-of temporal filtering. Nullable by
    /// convention — a nil tombstone means "still live."
    static func tombstonedHlc(_ name: String) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .hlc, nullable: true, role: .tombstonedHlc)
    }

    static func fingerprint(_ name: String, nullable: Bool = false) -> ColumnDeclaration {
        ColumnDeclaration(name: name, type: .fingerprint, nullable: nullable)
    }
}
