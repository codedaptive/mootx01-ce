// IDBinding.swift
//
// How a LocusKit id binds against the TEXT column that stores it, and how an
// id lookup matches both stored spellings (LOCUSKIT_SPEC § ID binding). The
// spellings are in LocusID.swift, the lookup predicates in
// StoragePredicate+IDLookup.swift.

import Foundation
import PersistenceKit

extension TypedValue {
    /// A LocusKit id bound as the text its column stores: `.text` of the
    /// UUID's uppercase hyphenated form (`UUID.uuidString`). This is the
    /// form Swift WRITES. A lookup does not bind it alone: it goes through
    /// `StoragePredicate.idEq` / `idIn`, which match both stored spellings.
    ///
    /// Every LocusKit id column (`nodes.id`, `nodes.parent_id`, and the rest)
    /// is declared TEXT. A `.uuid` value binds on PostgreSQL as a native uuid
    /// parameter, and PostgreSQL has no `text = uuid` operator, so a predicate
    /// on an id column fails; an insert of one assignment-casts to
    /// PostgreSQL's lowercase uuid text. Binding the text itself works on
    /// every backend:
    ///
    /// - SQLite: byte-identical to what a `.uuid` bind writes (both SQLite
    ///   ports store a `.uuid` as its uppercase text).
    /// - In-memory: a `.uuid` and its uppercase text are one stored value to
    ///   the predicate evaluator.
    /// - PostgreSQL: a text parameter against a TEXT column.
    ///
    /// - Parameter id: the id to bind.
    /// - Returns: `.text(id.uuidString)`.
    public static func idText(_ id: UUID) -> TypedValue {
        .text(id.uuidString)
    }
}
