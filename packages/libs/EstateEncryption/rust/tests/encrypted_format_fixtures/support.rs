//! The gate's fixtures and helpers: the committed fixture directory and its limits, the
//! expected counts, scratch directories, the four cases, and the source, key and content
//! every check and `write_fixtures` read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use estate_encryption::{exec, open_raw, VerificationCounts};
use rusqlite::Connection;

/// The committed fixture directory. It is resolved from the crate manifest, so the path does
/// not depend on the working directory `cargo test` was started from.
pub(super) const FIXTURE_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../conformance/fixtures/encrypted-format");

/// The environment variable that turns on `write_fixtures`. Only the value `1` counts.
pub(super) const WRITE_ENV: &str = "ESTATE_ENCRYPTION_WRITE_FIXTURES";

/// The 16-byte header every plaintext SQLite database starts with. A SQLCipher file encrypts
/// page 1 including this header, so a ciphertext fixture must not begin with it.
pub(super) const PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The largest committed fixture the gate accepts. The fixtures are binaries in the repository
/// and are kept small; a larger one is refused rather than committed silently.
pub(super) const MAX_FIXTURE_BYTES: u64 = 65_536;

pub(super) const TAMPER_OFFSET: usize = 6_144;

/// The wrong key G6 uses: 32 bytes of `0xff`. It differs from the fixture key in every byte.
pub(super) const WRONG_KEY: [u8; 32] = [0xff; 32];

/// The suffixes SQLite leaves beside a database. A fixture is complete only when none of them
/// is left beside it, because a sidecar holds pages the main file does not have yet.
pub(super) const SIDECARS: [&str; 3] = ["-wal", "-shm", "-journal"];

/// The four counts G3 expects `verify_encrypted_copy` to return for `source.sql`. The struct
/// field is `recall_traces`; the table it counts is `recall_trace`.
pub(super) const EXPECTED_COUNTS: VerificationCounts = VerificationCounts {
    drawers: 5,
    kg_facts: 3,
    tunnels: 4,
    recall_traces: 5,
};

/// Process-wide counter, so scratch directories never collide across parallel tests.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A fresh directory under the system temp directory, removed on drop.
pub(super) struct Scratch(PathBuf);

impl Scratch {
    /// Creates an empty directory whose name carries `tag`, this process id and a counter.
    pub(super) fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "estate-format-gate-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// The directory's path.
    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One producer and kind. `producer` is the port that wrote the fixture; `kind` is `estate`
/// (migrated in place) or `export` (an encrypted copy of the built source).
#[derive(Clone, Copy, Debug)]
pub(super) struct Case {
    pub(super) producer: &'static str,
    pub(super) kind: &'static str,
}

impl Case {
    /// The `<producer>/<kind>` label used in messages.
    pub(super) fn name(self) -> String {
        format!("{}/{}", self.producer, self.kind)
    }

    /// The committed fixture for this case: `<producer>/<kind>.sqlite` under the fixture directory.
    fn fixture(self) -> PathBuf {
        Path::new(FIXTURE_DIR)
            .join(self.producer)
            .join(format!("{}.sqlite", self.kind))
    }

    /// The committed fixture, after checking that it exists and is under `MAX_FIXTURE_BYTES`.
    /// A missing fixture panics here, so every case fails rather than skipping.
    pub(super) fn require_fixture(self) -> PathBuf {
        let path = self.fixture();
        let size = std::fs::metadata(&path)
            .map(|meta| meta.len())
            .unwrap_or_else(|_| {
                panic!(
                    "missing fixture {}: regenerate it per conformance/fixtures/encrypted-format/README.md \
                     (Regenerating); a missing fixture fails the gate, it is not skipped",
                    path.display()
                )
            });
        assert!(
            size < MAX_FIXTURE_BYTES,
            "fixture {} is {size} bytes; the limit is {MAX_FIXTURE_BYTES}",
            path.display()
        );
        path
    }

    /// Copies the committed fixture into `scratch` and returns the copy. A check works only on
    /// the copy: `verify_encrypted_copy` deletes a copy it condemns, and a tamper must not reach
    /// the committed file.
    pub(super) fn temp_copy(self, scratch: &Scratch) -> PathBuf {
        let target = scratch.path().join(format!("{}.sqlite", self.kind));
        std::fs::copy(self.require_fixture(), &target)
            .expect("copy the fixture into the scratch directory");
        target
    }
}

/// A scratch directory for one check and one case, named so a failure shows which one ran.
pub(super) fn case_scratch(check: &str, case: Case) -> Scratch {
    Scratch::new(&format!("{check}-{}-{}", case.producer, case.kind))
}

/// Reads `key.hex`: 64 lowercase hex digits and a newline. Returns the raw 32-byte key.
pub(super) fn read_key() -> [u8; 32] {
    let path = Path::new(FIXTURE_DIR).join("key.hex");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let hex = text.trim();
    assert!(
        hex.len() == 64 && hex.is_ascii(),
        "key.hex must hold 64 hex digits, found {} bytes",
        hex.len()
    );
    let mut key = [0u8; 32];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)
            .unwrap_or_else(|_| panic!("key.hex holds a non-hex digit at position {}", 2 * i));
    }
    key
}

/// Reads `expected-content.txt`, the rendering both ports must reproduce for `source.sql`.
pub(super) fn expected_content() -> String {
    let path = Path::new(FIXTURE_DIR).join("expected-content.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The table counts `source.sql` produces, keyed by table name. `all_table_counts` skips the
/// `sqlite_` tables, so `sqlite_sequence` is not in this map.
pub(super) fn expected_tables() -> BTreeMap<String, i64> {
    vec![("drawers", 5), ("kg_facts", 3), ("recall_trace", 5), ("tunnels", 4)]
        .into_iter()
        .map(|(name, count)| (name.to_string(), count))
        .collect()
}

/// The schema objects `source.sql` produces, in the order `schema_objects` returns them.
pub(super) fn expected_schema() -> Vec<String> {
    vec![
        "index:drawers_by_wing".to_string(),
        "trigger:drawers_trace".to_string(),
        "view:heavy_drawers".to_string(),
    ]
}

/// Builds the plaintext source at `dir/<name>` by running `source.sql` as one batch, with no key.
pub(super) fn build_source(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    let sql = std::fs::read_to_string(Path::new(FIXTURE_DIR).join("source.sql"))
        .expect("read source.sql");
    let conn = open_raw(&path, None).expect("open the plaintext source");
    exec(&conn, &sql, "build source").expect("run source.sql as one batch");
    drop(conn);
    path
}

/// The content rendering (fixtures README, "The content rendering"). For each query line of
/// `content-queries.sql`, in file order, the query line is written as it is, then each result
/// row follows with two spaces in front. Every line ends with `\n`. Empty lines and lines that
/// start with `--` are skipped, and a multi-line row prints each of its lines with the prefix,
/// the same as the shell rendering the fixtures were checked against.
pub(super) fn render_content(conn: &Connection) -> String {
    let queries = std::fs::read_to_string(Path::new(FIXTURE_DIR).join("content-queries.sql"))
        .expect("read content-queries.sql");
    let mut out = String::new();
    for line in queries.lines() {
        if line.is_empty() || line.starts_with("--") {
            continue;
        }
        out.push_str(line);
        out.push('\n');
        let mut stmt = conn
            .prepare(line)
            .unwrap_or_else(|e| panic!("prepare {line:?}: {e}"));
        let rows: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap_or_else(|e| panic!("query {line:?}: {e}"))
            .collect::<Result<_, _>>()
            .unwrap_or_else(|e| panic!("read the rows of {line:?}: {e}"));
        for row in rows {
            for part in row.split('\n') {
                out.push_str("  ");
                out.push_str(part);
                out.push('\n');
            }
        }
    }
    out
}

/// The path of a sidecar beside `path`: `path` with `suffix` appended to its file name.
pub(super) fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}
