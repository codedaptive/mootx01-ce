// LocusID.swift
//
// The stored spellings an id lookup matches, and the row selection over
// them (LOCUSKIT_SPEC § ID binding). The bind side is in IDBinding.swift.

import Foundation
import PersistenceKit

/// The stored spellings an id lookup matches (LOCUSKIT_SPEC § ID binding).
///
/// The two ports write a UUID id in different letter cases: Swift writes the
/// uppercase `uuidString`, Rust the lowercase `Uuid::to_string`. Stored bytes
/// are never rewritten, and a node id is a typed UUID in both ports' models,
/// so each port re-spells it when it writes a cross-reference
/// (`drawers.parent_node_id`, `nodes.parent_id`, `drawers.lineageID`). One
/// estate can therefore hold both spellings of one id, and a lookup has to
/// ask for both. The spelling list is PersistenceKit's
/// (`RowKeyDerivation.idSpellings(fromText:)`, PERSISTENCEKIT_SPEC D-5); the
/// Rust port's `id_spellings` / `text_id_spellings` take it from the same
/// rule (`id_spellings_from_text`).
public enum LocusID {
    /// Both spellings of `id`: uppercase, then lowercase, without repeats
    /// (`RowKeyDerivation.idSpellings(fromText:)` of its `uuidString`).
    public static func spellings(_ id: UUID) -> [String] {
        RowKeyDerivation.idSpellings(fromText: id.uuidString)
    }

    /// The spellings to look `text` up by
    /// (`RowKeyDerivation.idSpellings(fromText:)`): the text as given, then
    /// for UUID text its uppercase and lowercase forms, without repeats;
    /// any other text is looked up as given only.
    public static func spellings(_ text: String) -> [String] {
        RowKeyDerivation.idSpellings(fromText: text)
    }

    /// The union of `spellings(_:)` over `texts`, in first-seen order and
    /// without repeats.
    public static func spellings<S: Sequence>(_ texts: S) -> [String] where S.Element == String {
        // Non-UUID ids compare by stored bytes, not String's canonical equivalence.
        var seen = Set<Data>()
        var out: [String] = []
        for text in texts {
            for spelling in spellings(text) where seen.insert(Data(spelling.utf8)).inserted {
                out.append(spelling)
            }
        }
        return out
    }

    /// The comparison key for an id read from a row or supplied by a caller:
    /// the uppercase form of a UUID, the text as given otherwise. Two
    /// spellings of one UUID have one key.
    public static func key(_ text: String) -> String {
        RowKeyDerivation.uuid(fromText: text)?.uuidString ?? text
    }

    package static func storageText(_ value: TypedValue?) -> String? {
        switch value {
        case .text(let text)?: return text
        case .uuid(let uuid)?: return uuid.uuidString
        default: return nil
        }
    }

    package static func preferredRow(_ candidates: [StorageRow], column: String = "id", id: String) -> StorageRow? {
        for spelling in spellings(id) {
            if let row = candidates.first(where: { row in
                guard let stored = storageText(row[column]) else { return false }
                return stored.utf8.elementsEqual(spelling.utf8)
            }) { return row }
        }
        return nil
    }

    /// Read every ordinary spelling before choosing one physical row. Include
    /// the stored identity in projections so writes can key that exact row.
    static func preferredRow(table: String, column: String = "id", id: String,
                             filter: [StoragePredicate] = [], rows: any RowStore,
                             columns: [String]? = nil) async throws -> StorageRow? {
        let candidates = try await rows.query(table: table,
            where: .and([.idEq(Column(table: table, name: column), id)] + filter),
            orderBy: [], limit: nil, offset: nil,
            columns: columns.map { $0.contains(column) ? $0 : [column] + $0 })
        return preferredRow(candidates, column: column, id: id)
    }

    /// Complete-identity lookup for audited guards: UUID candidates include
    /// arbitrary ASCII case, then their complete stored key is byte-verified.
    /// Non-UUID text must match byte for byte. LIKE can stop at an embedded NUL
    /// on SQLite, so candidates have no limit: a false NUL-tail candidate must
    /// neither pass verification nor displace a complete match.
    static func matchingRows(table: String, column: String, id: String,
                             filter: [StoragePredicate], rows: any RowStore) async throws -> [StorageRow] {
        let col = Column(table: table, name: column)
        let identity = key(id)
        let candidate: StoragePredicate = RowKeyDerivation.uuid(fromText: id) == nil
            ? .eq(col, .text(id)) : .like(col, identity, escape: nil)
        return try await rows.query(table: table, where: .and([candidate] + filter),
                                    orderBy: [], limit: nil, offset: nil)
            .filter { row in
                guard case .text(let stored)? = row[column] else { return false }
                return key(stored).utf8.elementsEqual(identity.utf8)
            }
    }
}
