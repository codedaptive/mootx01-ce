/// A table the inbound rules guard, recognised by its name in any ASCII
/// letter case (rule 5).
///
/// SQLite resolves a table name with ASCII letter case folded, quoted
/// identifiers included, so a write naming `"CHUNKS"` or `"Corpus_Erasures"`
/// lands in `chunks` or `corpus_erasures`. A match on the exact lower-case
/// name alone would forward such a write past every rule. Only ASCII letters
/// fold, as in SQLite: a name with any other character names neither table
/// there, and PersistenceKit refuses a table name outside
/// `[A-Za-z_][A-Za-z0-9_]*` before it reaches a backend.
enum RuledTable: Equatable {
    case chunks
    case erasures

    /// The ruled table `name` designates in any ASCII letter case, or nil
    /// for every other table.
    init?(_ name: String) {
        if Self.equalFoldingASCIICase(name, RuledTable.chunks.name) {
            self = .chunks
        } else if Self.equalFoldingASCIICase(name, RuledTable.erasures.name) {
            self = .erasures
        } else {
            return nil
        }
    }

    /// The canonical lower-case name: the seam reads, writes and returns
    /// handles under it, whatever spelling the caller sent.
    var name: String {
        switch self {
        case .chunks: return "chunks"
        case .erasures: return CorpusErasureStore.tableName
        }
    }

    /// True when `a` and `b` are the same UTF-8 bytes once ASCII `A`-`Z`
    /// are folded to `a`-`z`; every other byte must match exactly.
    private static func equalFoldingASCIICase(_ a: String, _ b: String) -> Bool {
        a.utf8.count == b.utf8.count
            && zip(a.utf8, b.utf8).allSatisfy { foldASCII($0) == foldASCII($1) }
    }

    /// `byte` with ASCII `A`-`Z` mapped to `a`-`z` (bit 0x20 set).
    private static func foldASCII(_ byte: UInt8) -> UInt8 {
        (UInt8(ascii: "A")...UInt8(ascii: "Z")).contains(byte) ? byte | 0x20 : byte
    }
}
