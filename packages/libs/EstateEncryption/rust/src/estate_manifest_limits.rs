//! The names and limits the R-78 encrypted-estate scan reads: the manifest's name, the estate database suffix, the manifest's size and depth caps and the UTF-8 byte-order mark.

/// The name of an estate's manifest, which GeniusLocusKit writes beside the
/// estate database in the key directory (R-78 (a)).
pub(crate) const ESTATE_MANIFEST_NAME: &str = "estate.json";

/// The name suffix of an estate database path (R-78 (b)), matched against the raw
/// name bytes, case-sensitively. The name decides only whether an entry is a
/// candidate. The classifier decides whether a candidate blocks, from its bytes and
/// its links:
///
/// - `.sqlite`: GeniusLocusKit's `estate.sqlite` and `estate.queue.sqlite`,
///   moot-mgr's flat `<uuid>.sqlite`, and the shards of CorpusKit's sharded batch
///   import (B-29), which are written in the estate database's own directory:
///   `import-shard-<stem>-w<n>.sqlite` in the Rust port and
///   `import-shard-<stem>-s<n>.sqlite` in the Swift port.
///
/// Other SQLite-family names are not candidates. Each reason is written here so that
/// a later change to the suffix is a deliberate decision:
///
/// - `.sqlite3`: GeniusLocusKit's geometry-normalization sibling,
///   `<stem>.geo_normalize_tmp.sqlite3`, is its only production writer. The sibling
///   holds an unkeyed copy of the estate's data while it exists, and no store keeps
///   ciphertext under this suffix.
/// - `.db`: no production code writes a `.db` file. A non-SQLite `*.db` file that
///   holds bytes, such as another program's `Thumbs.db`, would classify `Ciphertext`
///   and refuse the first key with a restore-the-key message that does not fit it.
/// - `<name>.sqlite.encrypting`, migrate's working copy, and
///   `<name>.sqlite.pre-encryption`, its swap-aside copy, end in neither suffix.
///
/// The match is case-sensitive, so on a case-insensitive volume (the APFS default)
/// `ESTATE.SQLITE` is not a candidate and never blocks. No library writes an
/// upper-case name.
///
/// A symbolic link with a candidate name is followed only to classify it. A link to
/// a plaintext database is `Plaintext`. A link to a directory, a dangling link, or a
/// link to a zero-length file classifies `Ciphertext` and blocks, where a real
/// directory with the same name is `Absent`. `Empty` needs a regular file with one
/// link, so a link never classifies `Empty`.
///
/// SQLite's sidecars end `-wal`, `-shm` or `-journal`, so they never match; the
/// database itself decides, with its `-wal` and `-journal` (R-55).
pub(crate) const ESTATE_DATABASE_SUFFIX: &[u8] = b".sqlite";

/// The most bytes an estate manifest may hold. GeniusLocusKit's manifest is a
/// few hundred bytes; the cap stops a huge file at the manifest name from
/// being read whole before the create is refused.
pub(crate) const ESTATE_MANIFEST_MAX_BYTES: u64 = 65_536;

/// The deepest nesting of arrays and objects the manifest check passes to
/// SQLite. SQLite 3.39 and 3.53 were measured to limit JSON depth differently
/// (3.39 at 2000, 3.53 at 1000), so a manifest nested deeper is refused before
/// SQLite reads it, and the result does not depend on the SQLite release linked.
pub(crate) const ESTATE_MANIFEST_MAX_DEPTH: usize = 1000;

/// The UTF-8 byte-order mark. One at the start of a manifest is not part of the
/// JSON and is dropped before the check, as a JSON decoder drops it.
pub(crate) const UTF8_BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";
