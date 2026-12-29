// StoragePredicate+IDLookup.swift
//
// Id lookups that match both stored spellings of an id
// (LOCUSKIT_SPEC § ID binding; the spellings are LocusID's).

import Foundation
import PersistenceKit

extension StoragePredicate {
    /// The id lookup: `column` holds `id` in either stored spelling.
    /// `.in(column, [upper, lower])`, every value a text parameter, so it
    /// runs on SQLite, PostgreSQL and in-memory alike.
    public static func idEq(_ column: Column, _ id: UUID) -> StoragePredicate {
        .in(column, LocusID.spellings(id).map { .text($0) })
    }

    /// The id lookup for an id held as text: `column` holds the exact `text`
    /// or, for a UUID, its all-uppercase or all-lowercase form.
    public static func idEq(_ column: Column, _ text: String) -> StoragePredicate {
        .in(column, LocusID.spellings(text).map { .text($0) })
    }

    /// The set lookup: `column` holds any of `texts`, each in any of its
    /// `LocusID.spellings`.
    public static func idIn(_ column: Column, _ texts: [String]) -> StoragePredicate {
        .in(column, LocusID.spellings(texts).map { .text($0) })
    }

    /// The set lookup over typed ids.
    public static func idIn(_ column: Column, _ ids: [UUID]) -> StoragePredicate {
        .in(column, LocusID.spellings(ids.map(\.uuidString)).map { .text($0) })
    }
}
