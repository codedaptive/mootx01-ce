extension EstateEncryptionMigrator {
    /// The name of an estate's manifest, which GeniusLocusKit writes beside the
    /// estate database in the key directory (R-78 (a)).
    static let estateManifestName = "estate.json"

    /// The name suffix that makes a top-level entry an estate database
    /// candidate (R-78 (b)), matched byte for byte and case-sensitively. The
    /// name decides only whether an entry is a candidate; the classifier
    /// decides whether a candidate blocks, from its bytes and links.
    /// `.sqlite` is the suffix of GeniusLocusKit's `estate.sqlite` and
    /// `estate.queue.sqlite`, of CorpusKit's B-29 import shards
    /// (`import-shard-<stem>-s<n>.sqlite`, written in the estate's own
    /// directory), and of moot-mgr's flat `<uuid>.sqlite`. Every other name is
    /// not a candidate, so it never blocks, whatever its bytes. `.sqlite3` and
    /// `.db` are not candidates: no ciphertext store uses either suffix. The one
    /// production writer of `.sqlite3`, GeniusLocusKit's geometry-normalization
    /// sibling `<stem>.geo_normalize_tmp.sqlite3`, is an unkeyed plaintext copy,
    /// and no production code writes `.db`. A user's `Thumbs.db` must not block
    /// the first key. Staging `<name>.sqlite.encrypting` and sidelined
    /// `<name>.sqlite.pre-encryption` do not end `.sqlite`, so they are not
    /// candidates either. The match is case-sensitive: on a case-insensitive
    /// volume (the APFS default) `ESTATE.SQLITE` is not a candidate and never
    /// blocks, and no library writes an upper-case name. A symbolic link is
    /// followed only to classify it; a link to a directory, a dangling link, or
    /// a link to a zero-length file blocks. A real directory with the same name
    /// is `.absent`. `.empty` needs a regular file with one link, so a link never
    /// classifies `.empty`. SQLite's sidecars end `-wal`, `-shm` or `-journal`,
    /// so they are never candidates; the database itself decides, with its
    /// `-wal` and `-journal` (R-55).
    static let estateDatabaseSuffix = Array(".sqlite".utf8)

    /// The most bytes an estate manifest may hold. GeniusLocusKit's manifest is
    /// a few hundred bytes; the cap stops a huge file at the manifest name from
    /// being read whole before the create is refused.
    static let estateManifestMaxBytes = 65_536

    /// The deepest nesting of arrays and objects the manifest check passes to
    /// SQLite. SQLite releases limit JSON depth differently (3.39 at 2000, 3.53
    /// at 1000), so a manifest nested deeper is refused before SQLite reads it.
    /// The result then does not depend on the SQLite release linked.
    static let estateManifestMaxDepth = 1000

    /// The UTF-8 byte-order mark. One at the start of a manifest is not part of
    /// the JSON and is dropped before the check, as a JSON decoder drops it.
    static let utf8ByteOrderMark: [UInt8] = [0xEF, 0xBB, 0xBF]

    /// 1 when `?1` is valid JSON whose top-level `encryption` member is the
    /// text `encrypted`, else 0. `json_valid` guards `json_type`, which raises
    /// an error on malformed input; `coalesce` maps a missing member (NULL) to
    /// 0. Shared verbatim with the Rust port; `manifestShapeCheck` runs first,
    /// because SQLite releases do not evaluate it alike on every input.
    static let estateManifestEncryptedSQL = "SELECT CASE WHEN json_valid(?1) THEN "
        + "coalesce(json_type(?1, '$.encryption') = 'text' AND json_extract(?1, '$.encryption') = 'encrypted', 0) "
        + "ELSE 0 END"
}
