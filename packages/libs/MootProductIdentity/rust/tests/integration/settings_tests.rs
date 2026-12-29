// settings_tests.rs
//
// Verifies these contracts for moot_product_identity::settings:
//   (a) absent key → load() returns None → caller uses its computed default
//   (b) key set to a scratch path → load() returns that path
//   (c) seed_defaults_if_absent writes once on a fresh dir, leaves a
//       pre-set value alone on a second call (idempotency)
//   (d) C-2: a seeded default is nested under the configuration directory
//   (e) the readability rule: a config.json that fails it (U1-U7: byte-order
//       mark, repeated key, trailing comma, out-of-bound number, UTF-16, control
//       byte, nesting over 64) loads as the defaults, and seed_defaults_if_absent,
//       write_values and remove_values refuse it and leave its bytes unchanged.
//       The seeder also refuses, leaving bytes unchanged: a file it cannot read
//       (invalid UTF-8, mode 0o000 or 0o200; B-8a), readable text that is not
//       a settings object (B-14), empty or whitespace-only text, and a `daemon`
//       value that is not an object.
//   (f) B-14 atomicity: the seeder writes config.json through a temporary
//       sibling and a rename, so a failed write leaves the file unchanged and
//       no temporary file behind. B-20: the seeded path is written with `/`
//       unescaped.
//   (g) unix only, vectors V1-V18: a write keeps the mode of the file it
//       replaces; a write follows a symbolic link at config.json, or a chain of
//       up to 40 links, to the file the chain ends at and leaves every link a
//       link; a chain of more than 40 links, or a loop, is refused with the
//       write-failure reason and nothing changes; a link to a directory is
//       refused as unreadable; a dangling link's target is created at the path
//       the link names; a failed write leaves the target and the links
//       unchanged, with no temporary file behind; and a configuration directory
//       that cannot be searched, or a path that runs through a regular file, is
//       refused with the write-failure reason and nothing changes.
//   Also pinned: mootai.* limits and float literals for integer keys (B-10)
//   (h) the writer and the remover: write_values merges its keys in one write,
//       remove_values drops its keys and an emptied section, a removal with
//       nothing to remove writes nothing, and both refuse a file that is not an
//       object; the models.release_catalog key reads its default and writes
//       through the writer; a leftover fact_extraction.worker_executable key
//       survives the writers and the seeder.

use moot_product_identity::{paths, settings, storage};
use crate::scratch_dir::{read_config, tmp_dir, TempDir};
use std::path::{Path, PathBuf};

// ── helpers ──────────────────────────────────────────────────────────────────

fn write_config(dir: &Path, json: &str) {
    std::fs::write(dir.join("config.json"), json).expect("write config.json");
}

/// Writes raw bytes as `config.json`, for the vectors that are not UTF-8 text.
fn write_bytes(dir: &Path, bytes: &[u8]) {
    std::fs::write(dir.join("config.json"), bytes).expect("write config.json");
}

/// Lists the file names in `dir`, sorted, so a test can assert exactly which files
/// a seed left behind. A temporary sibling of `config.json` would show up here.
fn directory_entry_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("list scratch directory")
        .map(|entry| {
            entry
                .expect("read directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The seven `config.json` byte sequences the readability rule refuses. Each
/// holds a non-empty `daemon.stats_store`, so a lenient parse would find a path
/// to use; the rule is what keeps the file's value from being read or
/// overwritten. The label is the vector id used in test names and messages.
fn unreadable_vector(label: &str) -> Vec<u8> {
    match label {
        // A UTF-8 byte-order mark before the object.
        "U1" => {
            let mut bytes = vec![0xEF, 0xBB, 0xBF];
            bytes.extend_from_slice(br#"{"daemon":{"stats_store":"/x"}}"#);
            bytes
        }
        // The same key twice in one object.
        "U2" => br#"{"daemon":{"stats_store":"/x"},"daemon":{"stats_store":"/y"}}"#.to_vec(),
        // A trailing comma before the closing brace.
        "U3" => br#"{"daemon":{"stats_store":"/x"},}"#.to_vec(),
        // A number beyond the f64 range, in a sibling key.
        "U4" => br#"{"n":1e400,"daemon":{"stats_store":"/x"}}"#.to_vec(),
        // The object encoded as UTF-16LE: every other byte is NUL.
        "U5" => r#"{"daemon":{"stats_store":"/x"}}"#
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect(),
        // A control byte (0x01) between the object and the closing brace.
        "U6" => {
            let mut bytes = br#"{"daemon":{"stats_store":"/x"}"#.to_vec();
            bytes.extend_from_slice(&[0x01, b'}']);
            bytes
        }
        // Sixty-five levels of nesting counting the root object; the limit is 64.
        "U7" => format!(
            r#"{{"daemon":{{"stats_store":"/x"}},"deep":{}{}}}"#,
            "[".repeat(64),
            "]".repeat(64)
        )
        .into_bytes(),
        other => panic!("no unreadable vector named {other}"),
    }
}

/// Text that holds no settings object: four JSON values other than an object
/// (readable, so only the object check refuses them), then empty and
/// whitespace-only text (which the rule refuses as not well-formed).
const NON_OBJECT_TEXTS: [&str; 6] = ["[1,2]", "\"text\"", "42", "null", "", "  \n"];

// ── the mootai child's limits (`mootai.*`) ──────────────────────────────────

#[test]
fn mootai_limits_read_their_keys_and_keep_the_defaults_otherwise() {
    let dir = tmp_dir("mootai-limits");
    let defaults = settings::load(&dir);
    assert_eq!((defaults.mootai_idle_seconds, defaults.mootai_maximum_requests), (120, 256));
    write_config(&dir, r#"{"mootai":{"idle_seconds":30,"maximum_requests":0,"load_timeout_seconds":true}}"#);
    let set = settings::load(&dir);
    assert_eq!((set.mootai_idle_seconds, set.mootai_maximum_requests), (30, 256));
    write_config(&dir, r#"{"mootai":{"idle_seconds":"x"}}"#);
    assert_eq!(settings::load(&dir).mootai_idle_seconds, 120);
}

// ── float literals are malformed for integer keys (B-10) ────────────────────

/// A JSON number with a fraction or an exponent is a float, and a float is
/// malformed for an integer key, whether fractional (16.5) or whole-valued
/// (7.0, 1e3, 30.0, 1E3). Each such key keeps its default across `duties.*`,
/// `context_distill.*` and `mootai.*`; the integer control is read as written.
#[test]
fn float_literals_keep_the_default_for_integer_keys() {
    let dir = tmp_dir("float-literals");
    write_config(
        &dir,
        r#"{"duties":{"fact_extraction_batch":7.0,"subject_backfill_batch":16.5},"context_distill":{"reference_expansion_max_ratio":1e3},"mootai":{"idle_seconds":30.0,"maximum_requests":1E3}}"#,
    );
    let floats = settings::load(&dir);
    assert_eq!(floats.duty_fact_extraction_batch, 16);
    assert_eq!(floats.duty_subject_backfill_batch, 32);
    assert_eq!(floats.context_distill_reference_expansion_max_ratio, 64);
    assert_eq!(floats.mootai_idle_seconds, 120);
    assert_eq!(floats.mootai_maximum_requests, 256);
    write_config(&dir, r#"{"duties":{"fact_extraction_batch":7},"mootai":{"idle_seconds":30}}"#);
    let integers = settings::load(&dir);
    assert_eq!(integers.duty_fact_extraction_batch, 7);
    assert_eq!(integers.mootai_idle_seconds, 30);
}

// ── (a) absent key → None ────────────────────────────────────────────────────

#[test]
fn absent_file_returns_none() {
    let dir = tmp_dir("absent-file");
    let s = settings::load(&dir);
    assert!(
        s.daemon_stats_store.is_none(),
        "absent config.json must yield None so callers use their computed default"
    );
}

#[test]
fn present_file_absent_key_returns_none() {
    let dir = tmp_dir("absent-key");
    write_config(&dir, r#"{"daemon":{}}"#);
    let s = settings::load(&dir);
    assert!(
        s.daemon_stats_store.is_none(),
        "present file without daemon.stats_store must yield None"
    );
}

#[test]
fn empty_string_treated_as_absent() {
    let dir = tmp_dir("empty-string");
    write_config(&dir, r#"{"daemon":{"stats_store":""}}"#);
    let s = settings::load(&dir);
    assert!(
        s.daemon_stats_store.is_none(),
        "an empty string in the file must be treated as absent"
    );
}

// ── (b) key set → that path returned ─────────────────────────────────────────

#[test]
fn key_set_returns_override_path() {
    let dir = tmp_dir("key-set");
    let override_path = dir.join("custom-stats.sqlite");
    let override_str = override_path.to_str().unwrap();
    write_config(
        &dir,
        &format!(r#"{{"daemon":{{"stats_store":"{override_str}"}}}}"#),
    );
    let s = settings::load(&dir);
    assert_eq!(
        s.daemon_stats_store.as_deref(),
        Some(override_str),
        "daemon.stats_store in config.json must be returned verbatim"
    );
}

#[test]
fn key_set_unknown_keys_ignored() {
    let dir = tmp_dir("unknown-keys");
    let override_path = dir.join("custom-stats.sqlite");
    let override_str = override_path.to_str().unwrap();
    // Extra keys must not affect parsing.
    write_config(
        &dir,
        &format!(
            r#"{{"daemon":{{"stats_store":"{override_str}","future_key":"ignored"}},"other_section":{{}}}}"#
        ),
    );
    let s = settings::load(&dir);
    assert_eq!(
        s.daemon_stats_store.as_deref(),
        Some(override_str),
        "unknown keys must be ignored; the known key must still be returned"
    );
}

// ── (c) seed_defaults_if_absent — idempotency ─────────────────────────────────

#[test]
fn seed_writes_default_when_absent() {
    let dir = tmp_dir("seed-absent");
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str)
        .expect("seed must not error on a fresh directory");
    // Ok(false) means the file was written (key was absent).
    assert!(!result, "seed_defaults_if_absent must return Ok(false) when writing");
    let s = settings::load(&dir);
    assert_eq!(
        s.daemon_stats_store.as_deref(),
        Some(default_str),
        "after seeding, load() must return the seeded default path"
    );
}

#[test]
fn seed_preserves_preset_value() {
    let dir = tmp_dir("seed-preset");
    let custom_path = dir.join("operator-chosen.sqlite");
    let custom_str = custom_path.to_str().unwrap();
    // Operator pre-set the key before install ran.
    write_config(
        &dir,
        &format!(r#"{{"daemon":{{"stats_store":"{custom_str}"}}}}"#),
    );
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str)
        .expect("seed must not error when key is already present");
    // Ok(true) means the key was already present — no-op.
    assert!(result, "seed_defaults_if_absent must return Ok(true) when key already present");
    let s = settings::load(&dir);
    assert_eq!(
        s.daemon_stats_store.as_deref(),
        Some(custom_str),
        "seed_defaults_if_absent must NOT overwrite a pre-set value"
    );
}

// ── (e) an unreadable config.json is never overwritten ───────────────

/// A `config.json` whose bytes are not valid UTF-8 cannot be read as settings
/// text, so the seeder returns `Err` before any write and the file keeps every
/// byte it had. The bytes admit no UTF-8 reading: 0xFF and 0xFE never occur in
/// UTF-8, and 0xC3 0x28 is a two-byte lead followed by an ASCII byte, not a
/// continuation byte.
#[test]
fn seed_leaves_invalid_utf8_file_untouched() {
    let dir = tmp_dir("seed-invalid-utf8");
    let path = dir.join("config.json");
    let original: &[u8] = &[0xFF, 0xFE, 0x00, 0x7B, 0xC3, 0x28];
    std::fs::write(&path, original).expect("write invalid UTF-8 config.json");
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str);
    assert!(
        result.is_err(),
        "seed_defaults_if_absent must return Err for a config.json that is not valid UTF-8, got {result:?}"
    );
    assert_eq!(
        std::fs::read(&path).expect("read config.json after seeding"),
        original,
        "an invalid-UTF-8 config.json must be byte-identical after the seeder runs"
    );
}

/// Restores a file's or a directory's permission bits when dropped. The helper
/// `assert_unreadable_config_untouched` sets a file to a mode that denies reads
/// (0o000 or 0o200) and builds this guard with 0o644. The test
/// `seed_leaves_config_untouched_when_directory_is_read_only` sets a directory to
/// 0o555 and builds this guard with 0o755. Either way the mode is put back even
/// when an assertion panics, and the scratch directory can still be removed.
#[cfg(unix)]
struct RestoreMode {
    path: PathBuf,
    mode: u32,
}

#[cfg(unix)]
impl RestoreMode {
    fn restore(&self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(self.mode));
    }
}

#[cfg(unix)]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        self.restore();
    }
}

/// Asserts that a `config.json` the seeder cannot read is left alone: the seeder
/// returns `Err` and the file keeps its bytes and permission mode. `mode` is the
/// permission bits the file has when the seeder runs. POSIX permission bits do
/// not bind root, so when the file is readable anyway (a root process) the check
/// skips rather than assert a behaviour the environment cannot produce.
#[cfg(unix)]
fn assert_unreadable_config_untouched(label: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let dir = tmp_dir(label);
    let path = dir.join("config.json");
    let original: &[u8] = br#"{"other":1}"#;
    std::fs::write(&path, original).expect("write config.json");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
        .expect("chmod config.json");
    let guard = RestoreMode { path: path.clone(), mode: 0o644 };
    if std::fs::read(&path).is_ok() {
        eprintln!("skipped: config.json at mode {mode:o} is still readable (running as root?)");
        guard.restore();
        return;
    }
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str);
    let mode_after_seeding = std::fs::metadata(&path)
        .expect("stat config.json after seeding")
        .permissions()
        .mode() & 0o777;
    assert_eq!(
        mode_after_seeding,
        mode,
        "an unreadable config.json must keep mode {mode:o} after the seeder runs"
    );
    // Restore before reading: the file cannot be read while its mode denies reads.
    guard.restore();
    assert!(
        result.is_err(),
        "seed_defaults_if_absent must return Err for a config.json it cannot read (mode {mode:o}), got {result:?}"
    );
    assert_eq!(
        std::fs::read(&path).expect("read config.json after seeding"),
        original,
        "an unreadable config.json (mode {mode:o}) must be byte-identical after the seeder runs"
    );
}

/// A `config.json` with mode 0o000 cannot be read or opened for writing by a
/// non-root process, yet its mode does not stop a write: the seeder writes by
/// renaming a sibling over it in the writable directory. A seeder that fell back
/// to an empty map on a read error would replace the file, and this test would fail.
#[cfg(unix)]
#[test]
fn seed_leaves_permission_denied_file_untouched() {
    assert_unreadable_config_untouched("seed-permission-denied", 0o000);
}

/// A `config.json` with mode 0o200 (owner write-only) cannot be read but can be
/// written. This is the case that pins the read guard: a seeder that ignored the
/// read error would overwrite the file, and this test would fail.
#[cfg(unix)]
#[test]
fn seed_leaves_write_only_file_untouched() {
    assert_unreadable_config_untouched("seed-write-only", 0o200);
}

/// Seeds each text of `texts` in its own scratch directory and returns one line
/// per text the seeder did not refuse with its bytes unchanged. Every text runs,
/// so one run lists each failing text.
fn seed_text_failures(texts: &[&str]) -> Vec<String> {
    let mut failures = Vec::new();
    for (i, &text) in texts.iter().enumerate() {
        let dir = tmp_dir(&format!("seed-text-{i}"));
        write_config(&dir, text);
        let default_path = dir.join("moot-mgr/stats.sqlite");
        let result = settings::seed_defaults_if_absent(&dir, default_path.to_str().unwrap());
        let after = std::fs::read(dir.join("config.json")).expect("read config.json after seeding");
        let unchanged = after == text.as_bytes();
        if result.is_ok() || !unchanged {
            failures.push(format!("{text:?}: seeder returned {result:?}, bytes unchanged: {unchanged}"));
        }
    }
    failures
}

/// A readable file whose text is not a JSON object is refused (B-14): the seeder
/// returns `Err` and the file keeps its bytes. Each text here is valid JSON, so
/// the object check alone is what refuses it.
#[test]
fn seed_refuses_readable_non_object_text() {
    let failures = seed_text_failures(&["[1,2]", "\"text\"", "42", "null"]);
    assert!(
        failures.is_empty(),
        "readable non-object text must be refused with its bytes unchanged:\n{}",
        failures.join("\n")
    );
}

/// Text that is not JSON is refused by the readability rule, with its bytes
/// unchanged.
#[test]
fn seed_refuses_text_that_is_not_json() {
    let failures = seed_text_failures(&["not json"]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Empty and whitespace-only files hold no settings object, so the seeder
/// refuses them with the bytes unchanged.
#[test]
fn seed_refuses_empty_and_whitespace_only_text() {
    let failures = seed_text_failures(&["", "  \n"]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A readable object whose `daemon` value is not an object is refused.
/// `daemon` is present but holds no object (a number, a string, an array, or
/// null), so `stats_store` cannot be added without discarding that value; the
/// seeder returns `Err` and keeps the bytes.
#[test]
fn seed_refuses_a_daemon_value_that_is_not_an_object() {
    let failures = seed_text_failures(&[
        r#"{"daemon":5,"keep":1}"#,
        r#"{"daemon":"s"}"#,
        r#"{"daemon":[1]}"#,
        r#"{"daemon":null}"#,
    ]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A readable object without `daemon.stats_store` is written: the seeder adds
/// the default and keeps every other key.
#[test]
fn seed_keeps_other_keys_of_a_readable_object_without_stats_store() {
    let dir = tmp_dir("seed-keep-other");
    write_config(&dir, r#"{"keep":1}"#);
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str)
        .expect("seed must write a readable object without stats_store");
    assert!(!result, "seed_defaults_if_absent must return Ok(false) when it writes");
    let root = read_config(&dir);
    assert_eq!(root["keep"].as_i64(), Some(1), "keys unrelated to the seed must be kept");
    assert_eq!(root["daemon"]["stats_store"].as_str(), Some(default_str));
}

/// A `daemon` object without `stats_store` gains the default beside its other keys.
#[test]
fn seed_adds_stats_store_beside_other_daemon_keys() {
    let dir = tmp_dir("seed-beside-other");
    write_config(&dir, r#"{"daemon":{"other":1}}"#);
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str)
        .expect("seed must write a readable daemon object without stats_store");
    assert!(!result, "seed_defaults_if_absent must return Ok(false) when it writes");
    let root = read_config(&dir);
    assert_eq!(root["daemon"]["other"].as_i64(), Some(1), "daemon keys other than stats_store must be kept");
    assert_eq!(root["daemon"]["stats_store"].as_str(), Some(default_str));
}

// ── the readability rule: load reads an unreadable file as the defaults ──────

/// Loads the unreadable vector `label` and asserts every field is the default,
/// so no `daemon.stats_store` (or any other value) is read from it.
fn assert_load_reads_defaults(label: &str) {
    let dir = tmp_dir(&format!("load-{label}"));
    write_bytes(&dir, &unreadable_vector(label));
    assert_eq!(
        settings::load(&dir),
        settings::ProductSettings::default(),
        "{label}: an unreadable config.json must load as the defaults"
    );
}

#[test]
fn load_reads_defaults_for_u1_bom() {
    assert_load_reads_defaults("U1");
}

#[test]
fn load_reads_defaults_for_u2_repeated_key() {
    assert_load_reads_defaults("U2");
}

#[test]
fn load_reads_defaults_for_u3_trailing_comma() {
    assert_load_reads_defaults("U3");
}

#[test]
fn load_reads_defaults_for_u4_out_of_bound_number() {
    assert_load_reads_defaults("U4");
}

#[test]
fn load_reads_defaults_for_u5_utf16le() {
    assert_load_reads_defaults("U5");
}

#[test]
fn load_reads_defaults_for_u6_control_byte() {
    assert_load_reads_defaults("U6");
}

#[test]
fn load_reads_defaults_for_u7_nesting_65() {
    assert_load_reads_defaults("U7");
}

/// Empty and whitespace-only files load as the defaults.
#[test]
fn load_reads_defaults_for_empty_and_whitespace_only_text() {
    let mut failures = Vec::new();
    for (i, &text) in ["", "  \n"].iter().enumerate() {
        let dir = tmp_dir(&format!("load-blank-{i}"));
        write_config(&dir, text);
        if settings::load(&dir) != settings::ProductSettings::default() {
            failures.push(format!("{text:?} did not load as the defaults"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── the readability rule: seed refuses an unreadable file (B-8a) ─────────

/// Seeds the unreadable vector `label` and asserts the seeder returns `Err` and
/// the file keeps its bytes. Every vector holds a non-empty `daemon.stats_store`,
/// so a seeder that checked for the key before the rule would report it as
/// already seeded and return `Ok`.
fn assert_seed_refuses(label: &str) {
    let dir = tmp_dir(&format!("seed-{label}"));
    let path = dir.join("config.json");
    let original = unreadable_vector(label);
    write_bytes(&dir, &original);
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let result = settings::seed_defaults_if_absent(&dir, default_path.to_str().unwrap());
    assert!(result.is_err(), "{label}: seed_defaults_if_absent must return Err, got {result:?}");
    assert_eq!(
        std::fs::read(&path).expect("read config.json after seeding"),
        original,
        "{label}: an unreadable config.json must be byte-identical after the seeder runs"
    );
}

#[test]
fn seed_refuses_u1_bom() {
    assert_seed_refuses("U1");
}

#[test]
fn seed_refuses_u2_repeated_key() {
    assert_seed_refuses("U2");
}

#[test]
fn seed_refuses_u3_trailing_comma() {
    assert_seed_refuses("U3");
}

#[test]
fn seed_refuses_u4_out_of_bound_number() {
    assert_seed_refuses("U4");
}

#[test]
fn seed_refuses_u5_utf16le() {
    assert_seed_refuses("U5");
}

#[test]
fn seed_refuses_u6_control_byte() {
    assert_seed_refuses("U6");
}

#[test]
fn seed_refuses_u7_nesting_65() {
    assert_seed_refuses("U7");
}

// ── the readability rule: the writers refuse an unreadable file ──────────────

/// Writes `values` into `fact_extraction` of the unreadable vector `label` and
/// asserts `write_values` returns `Err` and the file keeps its bytes.
fn assert_write_values_refuses(label: &str) {
    let dir = tmp_dir(&format!("write-values-{label}"));
    let path = dir.join("config.json");
    let original = unreadable_vector(label);
    write_bytes(&dir, &original);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&dir, "fact_extraction", &values);
    assert!(result.is_err(), "{label}: write_values must return Err, got {result:?}");
    assert_eq!(
        std::fs::read(&path).expect("read config.json after writing"),
        original,
        "{label}: an unreadable config.json must be byte-identical after write_values"
    );
}

/// Removes `daemon.stats_store` from the unreadable vector `label` and asserts
/// `remove_values` returns `Err` and the file keeps its bytes.
fn assert_remove_values_refuses(label: &str) {
    let dir = tmp_dir(&format!("remove-values-{label}"));
    let path = dir.join("config.json");
    let original = unreadable_vector(label);
    write_bytes(&dir, &original);
    let result = settings::remove_values(&dir, "daemon", &["stats_store"]);
    assert!(result.is_err(), "{label}: remove_values must return Err, got {result:?}");
    assert_eq!(
        std::fs::read(&path).expect("read config.json after removing"),
        original,
        "{label}: an unreadable config.json must be byte-identical after remove_values"
    );
}

#[test]
fn write_values_refuses_u1_bom() {
    assert_write_values_refuses("U1");
}

#[test]
fn write_values_refuses_u2_repeated_key() {
    assert_write_values_refuses("U2");
}

#[test]
fn write_values_refuses_u3_trailing_comma() {
    assert_write_values_refuses("U3");
}

#[test]
fn write_values_refuses_u4_out_of_bound_number() {
    assert_write_values_refuses("U4");
}

#[test]
fn write_values_refuses_u5_utf16le() {
    assert_write_values_refuses("U5");
}

#[test]
fn write_values_refuses_u6_control_byte() {
    assert_write_values_refuses("U6");
}

#[test]
fn write_values_refuses_u7_nesting_65() {
    assert_write_values_refuses("U7");
}

#[test]
fn remove_values_refuses_u1_bom() {
    assert_remove_values_refuses("U1");
}

#[test]
fn remove_values_refuses_u2_repeated_key() {
    assert_remove_values_refuses("U2");
}

#[test]
fn remove_values_refuses_u3_trailing_comma() {
    assert_remove_values_refuses("U3");
}

#[test]
fn remove_values_refuses_u4_out_of_bound_number() {
    assert_remove_values_refuses("U4");
}

#[test]
fn remove_values_refuses_u5_utf16le() {
    assert_remove_values_refuses("U5");
}

#[test]
fn remove_values_refuses_u6_control_byte() {
    assert_remove_values_refuses("U6");
}

#[test]
fn remove_values_refuses_u7_nesting_65() {
    assert_remove_values_refuses("U7");
}

/// `write_values` refuses text that holds no settings object, empty text included.
#[test]
fn write_values_refuses_text_that_is_not_an_object() {
    let mut failures = Vec::new();
    for (i, &text) in NON_OBJECT_TEXTS.iter().enumerate() {
        let dir = tmp_dir(&format!("write-non-object-{i}"));
        write_config(&dir, text);
        let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
        let result = settings::write_values(&dir, "fact_extraction", &values);
        let after = std::fs::read(dir.join("config.json")).expect("read config.json after writing");
        if result.is_ok() || after != text.as_bytes() {
            failures.push(format!("{text:?}: write_values returned {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `remove_values` refuses text that holds no settings object, empty text included.
#[test]
fn remove_values_refuses_text_that_is_not_an_object() {
    let mut failures = Vec::new();
    for (i, &text) in NON_OBJECT_TEXTS.iter().enumerate() {
        let dir = tmp_dir(&format!("remove-non-object-{i}"));
        write_config(&dir, text);
        let result = settings::remove_values(&dir, "daemon", &["stats_store"]);
        let after = std::fs::read(dir.join("config.json")).expect("read config.json after removing");
        if result.is_ok() || after != text.as_bytes() {
            failures.push(format!("{text:?}: remove_values returned {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The exact reason each writer returns for a refused file (SPEC B-19). The
/// vectors and reasons are the Swift twin's: `writers_reportTheExactReasonForEachRefusedInput`
/// in `Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift`. Each case is checked
/// for both writers, and every refused file keeps its bytes.
#[test]
fn writers_report_the_exact_reason_for_each_refused_input() {
    let unreadable = "config.json is unreadable";
    let not_an_object = "config.json is not a JSON object";
    let cases: [(&str, Vec<u8>, &str); 5] = [
        ("U1 byte order mark", unreadable_vector("U1"), unreadable),
        ("U2 repeated key", unreadable_vector("U2"), unreadable),
        ("empty", Vec::new(), unreadable),
        ("array", b"[1,2]".to_vec(), not_an_object),
        (
            "non-object section",
            br#"{"fact_extraction":"text"}"#.to_vec(),
            "config.json fact_extraction is not a JSON object",
        ),
    ];
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let mut failures = Vec::new();
    for (i, (name, bytes, reason)) in cases.iter().enumerate() {
        let dir = tmp_dir(&format!("exact-reason-{i}"));
        write_bytes(&dir, bytes);
        let written = settings::write_values(&dir, "fact_extraction", &values).err();
        let removed = settings::remove_values(&dir, "fact_extraction", &["gguf"]).err();
        if written.as_deref() != Some(*reason) {
            failures.push(format!("{name}: write_values returned {written:?}, expected {reason:?}"));
        }
        if removed.as_deref() != Some(*reason) {
            failures.push(format!("{name}: remove_values returned {removed:?}, expected {reason:?}"));
        }
        let after = std::fs::read(dir.join("config.json")).expect("read config.json after the writers");
        if after != *bytes {
            failures.push(format!("{name}: a refused config.json must keep its bytes"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A `section` that is not a JSON object is refused by both writers, with the
/// file unchanged.
#[test]
fn writers_refuse_a_section_that_is_not_an_object() {
    let dir = tmp_dir("writers-section");
    let text = r#"{"daemon":5,"keep":1}"#;
    write_config(&dir, text);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let written = settings::write_values(&dir, "daemon", &values);
    assert!(written.is_err(), "write_values must refuse a non-object section, got {written:?}");
    let removed = settings::remove_values(&dir, "daemon", &["stats_store"]);
    assert!(removed.is_err(), "remove_values must refuse a non-object section, got {removed:?}");
    assert_eq!(
        std::fs::read(dir.join("config.json")).expect("read config.json after the writers"),
        text.as_bytes(),
        "a refused section must leave config.json byte-identical"
    );
}

/// A readable file is still written by `write_values`: the new key lands in its
/// section and every existing key is kept.
#[test]
fn write_values_still_writes_a_readable_object() {
    let dir = tmp_dir("write-readable");
    write_config(&dir, r#"{"keep":1}"#);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    settings::write_values(&dir, "fact_extraction", &values)
        .expect("write_values must write a readable object");
    let root = read_config(&dir);
    assert_eq!(root["keep"].as_i64(), Some(1));
    assert_eq!(root["fact_extraction"]["gguf"].as_str(), Some("/m.gguf"));
}

/// A readable file is still edited by `remove_values`: the named key goes, and
/// the section and every other key stay.
#[test]
fn remove_values_still_removes_from_a_readable_object() {
    let dir = tmp_dir("remove-readable");
    write_config(&dir, r#"{"daemon":{"stats_store":"/x","other":1},"keep":1}"#);
    settings::remove_values(&dir, "daemon", &["stats_store"])
        .expect("remove_values must edit a readable object");
    let root = read_config(&dir);
    assert!(root["daemon"]["stats_store"].is_null(), "the removed key must be gone");
    assert_eq!(root["daemon"]["other"].as_i64(), Some(1));
    assert_eq!(root["keep"].as_i64(), Some(1));
}

// ── (d) C-2 — seeded path resolves under the configuration directory ──────────

/// `storage::configuration_directory()` is the canonical per-platform
/// configuration directory for the Rust port. This test verifies:
///   - The directory is an absolute, non-empty path (so no caller can silently
///     build a relative path that resolves against an unknown cwd).
///   - A path seeded into a scratch directory is nested under that directory —
///     confirming that `paths::daemon_stats_store_default` +
///     `settings::seed_defaults_if_absent` compose correctly and that no Rust
///     caller builds a hand-crafted platform path that diverges from the product
///     identity (C-2).
///
/// On every non-Windows target, macOS included, the canonical path is
/// `${XDG_DATA_HOME:-~/.local/share}/mootx01/…`; on Windows it is under
/// `%LOCALAPPDATA%`. No platform path is hard-coded here; the injected scratch
/// directory avoids touching the developer's real config.
#[test]
fn settings_resolves_under_configuration_directory() {
    // Production default is absolute and non-empty.
    let prod_dir = storage::configuration_directory();
    let prod_str = prod_dir.to_string_lossy();
    assert!(!prod_str.is_empty(), "configuration_directory must be non-empty");
    assert!(
        prod_dir.is_absolute(),
        "configuration_directory must be absolute; got: {prod_str}"
    );

    // A seeded default is nested under the injected scratch directory.
    let scratch = tmp_dir("c2-nested");
    let default_path = paths::daemon_stats_store_default(&scratch);
    settings::seed_defaults_if_absent(&scratch, &default_path)
        .expect("seed must succeed on a fresh scratch directory");
    let loaded = settings::load(&scratch);
    assert!(
        loaded
            .daemon_stats_store
            .as_deref()
            .map(|p| p.starts_with(scratch.to_string_lossy().as_ref()))
            .unwrap_or(false),
        "seeded default must be nested under the injected configuration directory (C-2)"
    );
}

#[test]
fn seed_idempotent_second_call_preserves_first_default() {
    let dir = tmp_dir("seed-idempotent");
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    // First call: seeds the default.
    settings::seed_defaults_if_absent(&dir, default_str).unwrap();
    // Second call: no-op — key already present.
    let result = settings::seed_defaults_if_absent(&dir, default_str).unwrap();
    assert!(result, "second call must return Ok(true)");
    let s = settings::load(&dir);
    assert_eq!(
        s.daemon_stats_store.as_deref(),
        Some(default_str),
        "second call must leave the seeded value intact"
    );
}

// ── (f) the seeder's write is atomic (B-14) and writes `/` unescaped (B-20) ──

/// A seed that cannot create its temporary sibling leaves `config.json` alone
/// (SPEC B-14). The write is atomic: the seeder writes a temporary sibling and
/// renames it over `config.json`, and a rename needs write permission on the
/// directory. Here the directory is 0o555 while `config.json` itself is 0o644 and
/// writable, so a non-atomic in-place write would still succeed and rewrite the
/// file. The contract: the seed returns `Err`, the file keeps its bytes, and the
/// directory holds only `config.json`, with no temporary sibling left behind.
#[cfg(unix)]
#[test]
fn seed_leaves_config_untouched_when_directory_is_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tmp_dir("seed-read-only-dir");
    let path = dir.join("config.json");
    // A valid object without daemon.stats_store, so the seeder would write it.
    let original: &[u8] = br#"{"keep":1}"#;
    std::fs::write(&path, original).expect("write config.json");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
        .expect("chmod config.json");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555))
        .expect("chmod scratch directory");
    let guard = RestoreMode { path: dir.to_path_buf(), mode: 0o755 };
    // POSIX directory permission bits do not bind root. When a file can still be
    // created in the directory, the check skips rather than assert a behaviour the
    // environment cannot produce (the same probe-and-skip as the file tests above).
    let probe = dir.join("probe");
    if std::fs::File::create(&probe).is_ok() {
        eprintln!("skipped: a file can be created in the 0o555 directory (running as root?)");
        let _ = std::fs::remove_file(&probe);
        guard.restore();
        return;
    }
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let result = settings::seed_defaults_if_absent(&dir, default_path.to_str().unwrap());
    // Restore the mode before the directory is listed or the cleanup runs.
    guard.restore();
    let mut failures = Vec::new();
    if result.is_ok() {
        failures.push(format!(
            "seed returned {result:?}; a directory it cannot write to must make it return Err"
        ));
    }
    let after = std::fs::read(&path).expect("read config.json after seeding");
    if after != original {
        failures.push("config.json bytes changed; a failed seed must leave them unchanged".to_owned());
    }
    let names = directory_entry_names(&dir);
    if names != ["config.json"] {
        failures.push(format!("directory holds {names:?}; a failed seed must leave only config.json"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A successful seed leaves exactly `config.json` in its directory (SPEC B-14).
/// The atomic write's temporary sibling must be renamed onto `config.json`, not
/// left behind. The listing is taken after a real write (`Ok(false)`), so a
/// leftover temporary file would show up in it.
#[test]
fn seed_leaves_only_config_json_after_success() {
    let dir = tmp_dir("seed-only-config");
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let result = settings::seed_defaults_if_absent(&dir, default_path.to_str().unwrap())
        .expect("seed must succeed on an empty directory");
    assert!(!result, "seed_defaults_if_absent must return Ok(false) when it writes");
    assert_eq!(
        directory_entry_names(&dir),
        ["config.json"],
        "a successful seed must leave exactly config.json and no temporary file"
    );
}

/// The seeded `stats_store` path is written with `/` unescaped (SPEC B-20). A JSON
/// serializer may write `/` as `\/`. That is valid JSON and parses to the same
/// path, but the text differs, and the Swift writers' unescaped-slash check
/// (`writeValues_mergesTheKeysInOneWriteAndRefusesAFileThatIsNotAnObject`) pins
/// the unescaped form. The test asserts the text (no `\/`, and the path appears
/// as written) and the parsed value. It does not pin exact bytes, since key order
/// and whitespace are not part of the contract.
#[test]
fn seed_writes_the_path_with_slashes_unescaped() {
    let dir = tmp_dir("seed-unescaped-slashes");
    let default_path = "/var/lib/moot/stats.sqlite";
    let result = settings::seed_defaults_if_absent(&dir, default_path)
        .expect("seed must succeed on an empty directory");
    assert!(!result, "seed_defaults_if_absent must return Ok(false) when it writes");
    let text = std::fs::read_to_string(dir.join("config.json")).expect("read config.json");
    assert!(
        !text.contains(r"\/"),
        "config.json must not escape '/' as \\/, got:\n{text}"
    );
    assert!(
        text.contains("\"/var/lib/moot/stats.sqlite\""),
        "the seeded path must appear in config.json as written, got:\n{text}"
    );
    let root: serde_json::Value = serde_json::from_str(&text).expect("config.json must parse");
    assert_eq!(
        root["daemon"]["stats_store"].as_str(),
        Some(default_path),
        "the parsed daemon.stats_store must equal the seeded path"
    );
}

// ── permission bits and symbolic links (unix only) ──────────────────────────
//
// Vectors V1-V18 pin how the seeder, writeValues and removeValues share one write
// routine:
//   - a replacement keeps the permission bits of the file it replaces (V1-V4);
//   - a symbolic link at config.json is followed to its destination, and every
//     link in the chain stays a link: it is never replaced, removed or retargeted
//     (V5-V9);
//   - a dangling link is written at the path it names, and the directory that
//     path sits in is never created (V10, V11);
//   - a failed write leaves the destination and the links unchanged, with no
//     temporary file behind (V11, V12, V14);
//   - a chain of up to 40 links is followed link by link, so it is written even
//     where a single kernel path lookup through the same chain is refused (V15 is
//     a 33-link chain that must be written); a chain of more than 40 links, or a
//     loop, is refused with the write-failure reason and nothing changes (V13, V14);
//   - a link to a directory is refused as unreadable (V16);
//   - a configuration directory that cannot be searched, and a path that runs
//     through a regular file, are refused with the write-failure reason and
//     nothing changes (V17, V18).
// A test whose vector checks several facts collects every failed fact before it
// asserts, so one run lists them all. The section is unix-only, because it uses
// symbolic links and permission bits.

/// The write-failure reason every refused or failed write starts with, from the
/// writers and the seeder alike, when a link chain cannot be followed or written.
#[cfg(unix)]
const WRITE_FAILED: &str = "config.json could not be written: ";

/// The reason a `config.json` that cannot be read is refused with.
#[cfg(unix)]
const UNREADABLE_REASON: &str = "config.json is unreadable";

/// The parsed JSON in the file at `path`, following links, or `None` when the file
/// is missing, unreadable, or not JSON.
#[cfg(unix)]
fn json_at(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Why `path` does not have the permission bits `expected`, or `None` when it does.
/// Follows links, so a link is judged by the file it names. The bits are shown in
/// octal, as `chmod` takes them.
#[cfg(unix)]
fn mode_problem(path: &Path, expected: u32) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let actual = match std::fs::metadata(path) {
        Ok(meta) => meta.permissions().mode() & 0o777,
        Err(error) => return Some(format!("{} cannot be stat'ed: {error}", path.display())),
    };
    (actual != expected)
        .then(|| format!("{} must keep mode {expected:o}, got {actual:o}", path.display()))
}

/// Why `link` is not still a symbolic link whose destination is exactly
/// `destination`, or `None` when it is. Uses lstat and readlink, so a link that a
/// write replaced with a regular file is reported as no longer a link.
#[cfg(unix)]
fn link_problem(link: &Path, destination: &Path) -> Option<String> {
    let meta = match std::fs::symlink_metadata(link) {
        Ok(meta) => meta,
        Err(error) => return Some(format!("{} cannot be lstat'ed: {error}", link.display())),
    };
    if !meta.file_type().is_symlink() {
        return Some(format!("{} is no longer a symbolic link", link.display()));
    }
    match std::fs::read_link(link) {
        Ok(found) if found.as_path() == destination => None,
        Ok(found) => Some(format!(
            "{} must still point to {}, but it points to {}",
            link.display(),
            destination.display(),
            found.display()
        )),
        Err(error) => Some(format!("{} cannot be read: {error}", link.display())),
    }
}

/// Why `dir` does not hold exactly the file names `expected`, in any order, or
/// `None`. A temporary sibling left behind by a write shows up here.
#[cfg(unix)]
fn listing_problem(dir: &Path, expected: &[&str]) -> Option<String> {
    let mut expected: Vec<&str> = expected.to_vec();
    expected.sort_unstable();
    let names = directory_entry_names(dir);
    (names != expected)
        .then(|| format!("{} holds {names:?}, expected {expected:?}", dir.display()))
}

/// The names as string slices, for `listing_problem`.
#[cfg(unix)]
fn as_strs(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}

/// Creates `path` holding `json`, then sets its permission bits to `mode`.
#[cfg(unix)]
fn write_json_file(path: &Path, json: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, json).expect("write json file");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("chmod json file");
}

/// Makes `<base>/config` and `<base>/other`, both empty, and returns the guard for
/// `base` with `config` and `other`. Keeping the guard keeps both directories, and
/// every link target inside them, until the test ends.
#[cfg(unix)]
fn config_and_other(label: &str) -> (TempDir, PathBuf, PathBuf) {
    let base = tmp_dir(label);
    let config = base.join("config");
    let other = base.join("other");
    std::fs::create_dir_all(&config).expect("create configuration directory");
    std::fs::create_dir_all(&other).expect("create other directory");
    (base, config, other)
}

/// Makes `<config>/config.json` a symbolic link to `destination`, stored exactly as
/// given: an absolute destination stays absolute, and a relative one is resolved
/// against the directory that holds the link.
#[cfg(unix)]
fn link_config(config: &Path, destination: &Path) {
    std::os::unix::fs::symlink(destination, config.join("config.json"))
        .expect("create config.json link");
}

/// Why a write that failed returned a different result from the write-failure
/// reason: `result` must be an `Err` whose message starts with `prefix`. The seeder's
/// result is mapped by `seed_as_unit` first, so one check serves all three entry points.
#[cfg(unix)]
fn err_prefix_problem(result: &Result<(), String>, prefix: &str) -> Option<String> {
    match result {
        Err(error) if error.starts_with(prefix) => None,
        other => Some(format!("must return Err starting {prefix:?}, got {other:?}")),
    }
}

/// The seeder's result as `Result<(), String>`, the shape the writers return, so
/// `err_prefix_problem` checks all three entry points the same way.
#[cfg(unix)]
fn seed_as_unit(result: std::io::Result<bool>) -> Result<(), String> {
    result.map(|_| ()).map_err(|error| error.to_string())
}

/// The destination the link at `index` of a chain must hold: the next link's name,
/// relative so it resolves against the directory that holds the link, or
/// `destination` itself for the last link, stored as given.
#[cfg(unix)]
fn chain_destination(names: &[String], index: usize, destination: &Path) -> PathBuf {
    match names.get(index + 1) {
        Some(next) => PathBuf::from(next),
        None => destination.to_path_buf(),
    }
}

/// The link names of a chain of `total_links` links: `config.json`, then `l1` up to
/// `l<total_links - 1>`.
#[cfg(unix)]
fn chain_names(total_links: usize) -> Vec<String> {
    std::iter::once("config.json".to_owned())
        .chain((1..total_links).map(|i| format!("l{i}")))
        .collect()
}

/// Makes the chain of `total_links` links in `config`, ending at `destination`, and
/// returns the link names in chain order. Each link is stored as `chain_destination`
/// gives it.
#[cfg(unix)]
fn make_link_chain(config: &Path, total_links: usize, destination: &Path) -> Vec<String> {
    let names = chain_names(total_links);
    for index in 0..names.len() {
        let target = chain_destination(&names, index, destination);
        std::os::unix::fs::symlink(&target, config.join(&names[index]))
            .expect("create chain link");
    }
    names
}

/// The problems with the chain `names` in `config`: each link must still hold the
/// destination `make_link_chain` stored in it. A link that a write replaced, removed,
/// or retargeted shows up here.
#[cfg(unix)]
fn chain_problems(config: &Path, names: &[String], destination: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for index in 0..names.len() {
        let expected = chain_destination(names, index, destination);
        problems.extend(link_problem(&config.join(&names[index]), &expected));
    }
    problems
}

/// A chain of symbolic links from `config.json` to `other/target.json`, built by
/// `make_chain`.
#[cfg(unix)]
struct Chain {
    /// Keeps the scratch tree, and so the link targets, until the test ends.
    _base: TempDir,
    config: PathBuf,
    other: PathBuf,
    target: PathBuf,
    /// The link names in chain order, `config.json` first.
    names: Vec<String>,
}

/// Builds a chain of `total_links` links from `config.json` to `other/target.json`,
/// which holds `original`.
#[cfg(unix)]
fn make_chain(label: &str, total_links: usize, original: &[u8]) -> Chain {
    let (base, config, other) = config_and_other(label);
    let target = other.join("target.json");
    std::fs::write(&target, original).expect("write target.json");
    let names = make_link_chain(&config, total_links, &target);
    Chain { _base: base, config, other, target, names }
}

/// Why a write refused through `chain` changed something, or an empty list when it
/// did not. The target must keep `original`, every link must still be the link it
/// was, and neither directory may hold a file it did not hold before, so a temporary
/// sibling left behind would show up.
#[cfg(unix)]
fn refused_chain_problems(chain: &Chain, original: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    if std::fs::read(&chain.target).ok().as_deref() != Some(original) {
        problems.push("target.json bytes changed; a refused write must leave them unchanged".to_owned());
    }
    problems.extend(chain_problems(&chain.config, &chain.names, &chain.target));
    problems.extend(listing_problem(&chain.config, &as_strs(&chain.names)));
    problems.extend(listing_problem(&chain.other, &["target.json"]));
    problems
}

/// Makes `config.json` and `loopb`, in `config`, two links that name each other:
/// `config.json` names `loopb`, and `loopb` names `config.json`.
#[cfg(unix)]
fn make_two_link_loop(config: &Path) {
    link_config(config, Path::new("loopb"));
    std::os::unix::fs::symlink("config.json", config.join("loopb")).expect("create loopb link");
}

/// Why the loop built by `make_two_link_loop` is not still two links that name each
/// other, with no other file in `config`, or an empty list when it is. A temporary
/// sibling left by a failed write would show up in the listing.
#[cfg(unix)]
fn loop_problems(config: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    problems.extend(link_problem(&config.join("config.json"), Path::new("loopb")));
    problems.extend(link_problem(&config.join("loopb"), Path::new("config.json")));
    problems.extend(listing_problem(config, &["config.json", "loopb"]));
    problems
}

/// Makes `other/as-dir`, an empty directory, and links `config.json` to it. Returns
/// the guard with the config and other directories.
#[cfg(unix)]
fn config_linked_to_directory(label: &str) -> (TempDir, PathBuf, PathBuf) {
    let (base, config, other) = config_and_other(label);
    let linked = other.join("as-dir");
    std::fs::create_dir(&linked).expect("create the linked directory");
    link_config(&config, &linked);
    (base, config, other)
}

/// Why a refused write through a `config.json` that links to `other/as-dir` changed
/// something, or an empty list when it did not: the link must still name the
/// directory, the directory must still be empty, and neither `config` nor `other`
/// may hold a new file.
#[cfg(unix)]
fn link_to_directory_problems(config: &Path, other: &Path) -> Vec<String> {
    let linked = other.join("as-dir");
    let mut problems = Vec::new();
    problems.extend(link_problem(&config.join("config.json"), &linked));
    problems.extend(listing_problem(&linked, &[]));
    problems.extend(listing_problem(config, &["config.json"]));
    problems.extend(listing_problem(other, &["as-dir"]));
    problems
}

// ── V1-V4: a replacement keeps the mode of the file it replaces ──────────────

/// Shared body of V1 and V2: writeValues over a regular `config.json` created with
/// `mode` keeps the new value and the mode.
#[cfg(unix)]
fn write_values_keeps_mode(vector: &str, mode: u32) {
    let dir = tmp_dir(&format!("{vector}-write-{mode:o}"));
    let path = dir.join("config.json");
    write_json_file(&path, r#"{"keep":1}"#, mode);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&dir, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("write_values returned Err({error:?})"));
    }
    if !json_at(&path)
        .is_some_and(|root| root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf"))
    {
        failures.push("config.json must hold fact_extraction.gguf = /m.gguf".to_owned());
    }
    failures.extend(mode_problem(&path, mode));
    assert!(failures.is_empty(), "{vector}:\n{}", failures.join("\n"));
}

/// V1: writeValues over a regular 0600 `config.json` writes the value and keeps 0600.
#[cfg(unix)]
#[test]
fn v1_write_values_keeps_a_0600_mode_on_a_regular_file() {
    write_values_keeps_mode("V1", 0o600);
}

/// V2: writeValues over a regular 0640 `config.json` writes the value and keeps 0640.
#[cfg(unix)]
#[test]
fn v2_write_values_keeps_a_0640_mode_on_a_regular_file() {
    write_values_keeps_mode("V2", 0o640);
}

/// V3: the seeder over a regular 0600 `config.json` with no `stats_store` writes the
/// default and keeps 0600.
#[cfg(unix)]
#[test]
fn v3_seed_keeps_a_0600_mode_on_a_regular_file() {
    let dir = tmp_dir("v3-seed-0600");
    let path = dir.join("config.json");
    write_json_file(&path, r#"{"keep":1}"#, 0o600);
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&dir, default_str);
    let mut failures: Vec<String> = Vec::new();
    if !matches!(&result, Ok(false)) {
        failures.push(format!("seed_defaults_if_absent returned {result:?}, expected Ok(false)"));
    }
    if !json_at(&path)
        .is_some_and(|root| root["daemon"]["stats_store"].as_str() == Some(default_str))
    {
        failures.push(format!("config.json must hold daemon.stats_store = {default_str}"));
    }
    failures.extend(mode_problem(&path, 0o600));
    assert!(failures.is_empty(), "V3:\n{}", failures.join("\n"));
}

/// V4: removeValues over a regular 0600 `config.json` removes the named key, keeps
/// its sibling key, and keeps 0600.
#[cfg(unix)]
#[test]
fn v4_remove_values_keeps_a_0600_mode_on_a_regular_file() {
    let dir = tmp_dir("v4-remove-0600");
    let path = dir.join("config.json");
    write_json_file(
        &path,
        r#"{"fact_extraction":{"gguf":"/m.gguf","keep":"x"}}"#,
        0o600,
    );
    let result = settings::remove_values(&dir, "fact_extraction", &["gguf"]);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("remove_values returned Err({error:?})"));
    }
    if !json_at(&path).is_some_and(|root| {
        root["fact_extraction"]["gguf"].is_null()
            && root["fact_extraction"]["keep"].as_str() == Some("x")
    }) {
        failures.push(
            "config.json must lose fact_extraction.gguf and keep fact_extraction.keep = x"
                .to_owned(),
        );
    }
    failures.extend(mode_problem(&path, 0o600));
    assert!(failures.is_empty(), "V4:\n{}", failures.join("\n"));
}

// ── V5-V9: a symbolic link at config.json is followed and kept ───────────────

/// V5: writeValues through an absolute link writes the destination. The link stays a
/// link to the same path, the destination keeps 0600, and no temporary file is left
/// in either directory.
#[cfg(unix)]
#[test]
fn v5_write_values_through_an_absolute_link_writes_the_target() {
    let (_base, config, other) = config_and_other("v5-absolute");
    let target = other.join("target.json");
    write_json_file(&target, "{}", 0o600);
    link_config(&config, &target);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("write_values returned Err({error:?})"));
    }
    failures.extend(link_problem(&config.join("config.json"), &target));
    if !json_at(&target)
        .is_some_and(|root| root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf"))
    {
        failures.push("target.json must hold fact_extraction.gguf = /m.gguf".to_owned());
    }
    failures.extend(mode_problem(&target, 0o600));
    failures.extend(listing_problem(&config, &["config.json"]));
    failures.extend(listing_problem(&other, &["target.json"]));
    assert!(failures.is_empty(), "V5:\n{}", failures.join("\n"));
}

/// V6: as V5, with a relative link (`../other/target.json`) resolved against the
/// configuration directory that holds it.
#[cfg(unix)]
#[test]
fn v6_write_values_through_a_relative_link_writes_the_target() {
    let (_base, config, other) = config_and_other("v6-relative");
    let target = other.join("target.json");
    write_json_file(&target, "{}", 0o600);
    let destination = Path::new("../other/target.json");
    link_config(&config, destination);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("write_values returned Err({error:?})"));
    }
    failures.extend(link_problem(&config.join("config.json"), destination));
    if !json_at(&target)
        .is_some_and(|root| root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf"))
    {
        failures.push("target.json must hold fact_extraction.gguf = /m.gguf".to_owned());
    }
    failures.extend(mode_problem(&target, 0o600));
    failures.extend(listing_problem(&config, &["config.json"]));
    failures.extend(listing_problem(&other, &["target.json"]));
    assert!(failures.is_empty(), "V6:\n{}", failures.join("\n"));
}

/// V7: writeValues through a chain of two links keeps both links. config.json is an
/// absolute link to `other/link2.json`, which is a relative link to `target.json` in
/// the same directory.
#[cfg(unix)]
#[test]
fn v7_write_values_through_a_two_link_chain_keeps_every_link() {
    let (_base, config, other) = config_and_other("v7-chain");
    let target = other.join("target.json");
    write_json_file(&target, "{}", 0o600);
    let link2 = other.join("link2.json");
    std::os::unix::fs::symlink("target.json", &link2).expect("create link2.json");
    link_config(&config, &link2);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("write_values returned Err({error:?})"));
    }
    failures.extend(link_problem(&config.join("config.json"), &link2));
    failures.extend(link_problem(&link2, Path::new("target.json")));
    if !json_at(&target)
        .is_some_and(|root| root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf"))
    {
        failures.push("target.json must hold fact_extraction.gguf = /m.gguf".to_owned());
    }
    failures.extend(mode_problem(&target, 0o600));
    failures.extend(listing_problem(&config, &["config.json"]));
    failures.extend(listing_problem(&other, &["link2.json", "target.json"]));
    assert!(failures.is_empty(), "V7:\n{}", failures.join("\n"));
}

/// V8: the seeder through an absolute link writes `daemon.stats_store` into the
/// destination. The link stays a link and the destination keeps 0600.
#[cfg(unix)]
#[test]
fn v8_seed_through_an_absolute_link_writes_the_target() {
    let (_base, config, other) = config_and_other("v8-seed-link");
    let target = other.join("target.json");
    write_json_file(&target, "{}", 0o600);
    link_config(&config, &target);
    let default_path = other.join("stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&config, default_str);
    let mut failures: Vec<String> = Vec::new();
    if !matches!(&result, Ok(false)) {
        failures.push(format!("seed_defaults_if_absent returned {result:?}, expected Ok(false)"));
    }
    failures.extend(link_problem(&config.join("config.json"), &target));
    if !json_at(&target)
        .is_some_and(|root| root["daemon"]["stats_store"].as_str() == Some(default_str))
    {
        failures.push("target.json must hold daemon.stats_store = the seeded path".to_owned());
    }
    failures.extend(mode_problem(&target, 0o600));
    failures.extend(listing_problem(&config, &["config.json"]));
    failures.extend(listing_problem(&other, &["target.json"]));
    assert!(failures.is_empty(), "V8:\n{}", failures.join("\n"));
}

/// V9: removeValues through an absolute link removes the key from the destination.
/// The link stays a link, the sibling key is kept, and the destination keeps 0600.
#[cfg(unix)]
#[test]
fn v9_remove_values_through_an_absolute_link_edits_the_target() {
    let (_base, config, other) = config_and_other("v9-remove-link");
    let target = other.join("target.json");
    write_json_file(&target, r#"{"daemon":{"stats_store":"/x"},"keep":1}"#, 0o600);
    link_config(&config, &target);
    let result = settings::remove_values(&config, "daemon", &["stats_store"]);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("remove_values returned Err({error:?})"));
    }
    failures.extend(link_problem(&config.join("config.json"), &target));
    if !json_at(&target).is_some_and(|root| {
        root["daemon"]["stats_store"].is_null() && root["keep"].as_i64() == Some(1)
    }) {
        failures.push("target.json must lose daemon.stats_store and keep keep = 1".to_owned());
    }
    failures.extend(mode_problem(&target, 0o600));
    failures.extend(listing_problem(&config, &["config.json"]));
    failures.extend(listing_problem(&other, &["target.json"]));
    assert!(failures.is_empty(), "V9:\n{}", failures.join("\n"));
}

// ── V10-V12: dangling links and failed writes through a link ─────────────────

/// V10: `config.json` is a dangling link to `other/missing.json`, a file that does not
/// exist in a directory that does. writeValues and the seeder create `missing.json`
/// and the link stays a link. removeValues is a no-op: it creates nothing and the
/// link stays dangling.
#[cfg(unix)]
#[test]
fn v10_dangling_link_write_and_seed_create_the_target_and_remove_is_a_noop() {
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let mut failures: Vec<String> = Vec::new();

    // writeValues creates the target the link names.
    let (_write_base, write_dir, write_other) = config_and_other("v10-write");
    let write_target = write_other.join("missing.json");
    link_config(&write_dir, &write_target);
    let result = settings::write_values(&write_dir, "fact_extraction", &values);
    if let Err(error) = &result {
        failures.push(format!("writeValues returned Err({error:?})"));
    }
    failures.extend(link_problem(&write_dir.join("config.json"), &write_target));
    if !json_at(&write_target)
        .is_some_and(|root| root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf"))
    {
        failures.push("writeValues: missing.json must hold fact_extraction.gguf = /m.gguf".to_owned());
    }
    failures.extend(listing_problem(&write_dir, &["config.json"]));
    failures.extend(listing_problem(&write_other, &["missing.json"]));

    // The seeder creates the target the link names.
    let (_seed_base, seed_dir, seed_other) = config_and_other("v10-seed");
    let seed_target = seed_other.join("missing.json");
    link_config(&seed_dir, &seed_target);
    let default_path = seed_other.join("stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&seed_dir, default_str);
    if !matches!(&result, Ok(false)) {
        failures.push(format!("seed returned {result:?}, expected Ok(false)"));
    }
    failures.extend(link_problem(&seed_dir.join("config.json"), &seed_target));
    if !json_at(&seed_target)
        .is_some_and(|root| root["daemon"]["stats_store"].as_str() == Some(default_str))
    {
        failures.push("seed: missing.json must hold daemon.stats_store = the seeded path".to_owned());
    }
    failures.extend(listing_problem(&seed_dir, &["config.json"]));
    failures.extend(listing_problem(&seed_other, &["missing.json"]));

    // removeValues on a dangling link does nothing.
    let (_remove_base, remove_dir, remove_other) = config_and_other("v10-remove");
    let remove_target = remove_other.join("missing.json");
    link_config(&remove_dir, &remove_target);
    let result = settings::remove_values(&remove_dir, "fact_extraction", &["gguf"]);
    if let Err(error) = &result {
        failures.push(format!("removeValues returned Err({error:?}), expected Ok(())"));
    }
    failures.extend(link_problem(&remove_dir.join("config.json"), &remove_target));
    if remove_target.exists() {
        failures.push("removeValues: missing.json must not be created".to_owned());
    }
    failures.extend(listing_problem(&remove_other, &[]));
    failures.extend(listing_problem(&remove_dir, &["config.json"]));

    assert!(failures.is_empty(), "V10:\n{}", failures.join("\n"));
}

/// V11: a dangling link into a directory that does not exist fails the write with the
/// write-failure reason, for writeValues and for the seeder alike. Each link stays a
/// link, the missing directory is not created, and no temporary file is left in
/// either directory.
#[cfg(unix)]
#[test]
fn v11_dangling_link_into_a_missing_directory_fails_the_write() {
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let mut failures: Vec<String> = Vec::new();

    // writeValues through the dangling link.
    let (_write_base, write_dir, write_other) = config_and_other("v11-write-missing-dir");
    let write_missing = write_other.join("nonexistent");
    let write_target = write_missing.join("x.json");
    link_config(&write_dir, &write_target);
    let result = settings::write_values(&write_dir, "fact_extraction", &values);
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(link_problem(&write_dir.join("config.json"), &write_target));
    if write_missing.exists() {
        failures.push(format!("{} must not be created", write_missing.display()));
    }
    failures.extend(listing_problem(&write_dir, &["config.json"]));
    failures.extend(listing_problem(&write_other, &[]));

    // The seeder through the same kind of dangling link.
    let (_seed_base, seed_dir, seed_other) = config_and_other("v11-seed-missing-dir");
    let seed_missing = seed_other.join("nonexistent");
    let seed_target = seed_missing.join("x.json");
    link_config(&seed_dir, &seed_target);
    let default_path = seed_other.join("stats.sqlite");
    let result = seed_as_unit(settings::seed_defaults_if_absent(
        &seed_dir,
        default_path.to_str().unwrap(),
    ));
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(link_problem(&seed_dir.join("config.json"), &seed_target));
    if seed_missing.exists() {
        failures.push(format!("{} must not be created", seed_missing.display()));
    }
    failures.extend(listing_problem(&seed_dir, &["config.json"]));
    failures.extend(listing_problem(&seed_other, &[]));

    assert!(failures.is_empty(), "V11:\n{}", failures.join("\n"));
}

/// V12: writeValues through an absolute link into a directory the process cannot
/// write fails with the write-failure reason. The destination keeps its bytes, the
/// link stays a link, and no temporary file is left in the destination's directory.
#[cfg(unix)]
#[test]
fn v12_failed_write_through_a_link_leaves_target_and_link_unchanged() {
    use std::os::unix::fs::PermissionsExt;
    let (_base, config, other) = config_and_other("v12-read-only-target");
    let target = other.join("target.json");
    let original: &[u8] = br#"{"keep":1}"#;
    write_json_file(&target, r#"{"keep":1}"#, 0o644);
    link_config(&config, &target);
    std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o555))
        .expect("chmod target directory");
    let guard = RestoreMode { path: other.clone(), mode: 0o755 };
    // POSIX directory permission bits do not bind root. When a file can still be
    // created in the 0o555 directory, the test skips rather than assert a behaviour
    // the environment cannot produce (the same probe-and-skip as
    // `seed_leaves_config_untouched_when_directory_is_read_only`).
    let probe = other.join("probe");
    if std::fs::File::create(&probe).is_ok() {
        eprintln!("skipped: a file can be created in the 0o555 directory (running as root?)");
        let _ = std::fs::remove_file(&probe);
        guard.restore();
        return;
    }
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&config, "fact_extraction", &values);
    // Restore the mode before the directory is listed or the cleanup runs.
    guard.restore();
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    if std::fs::read(&target).ok().as_deref() != Some(original) {
        failures.push("target.json bytes changed; a failed write must leave them unchanged".to_owned());
    }
    failures.extend(link_problem(&config.join("config.json"), &target));
    failures.extend(listing_problem(&other, &["target.json"]));
    failures.extend(listing_problem(&config, &["config.json"]));
    assert!(failures.is_empty(), "V12:\n{}", failures.join("\n"));
}

// ── V13-V16: loops, chains of more than 40 links, and links to directories ───

/// V13: the seeder refuses a two-link loop with the write-failure reason. Both links
/// stay links to each other and no temporary file is left behind.
#[cfg(unix)]
#[test]
fn v13_seed_refuses_a_two_link_loop_and_keeps_the_links() {
    let dir = tmp_dir("v13-seed-loop");
    make_two_link_loop(&dir);
    let default_path = dir.join("moot-mgr/stats.sqlite");
    let result = seed_as_unit(settings::seed_defaults_if_absent(
        &dir,
        default_path.to_str().unwrap(),
    ));
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(loop_problems(&dir));
    assert!(failures.is_empty(), "V13 seed:\n{}", failures.join("\n"));
}

/// V13: writeValues refuses a two-link loop with the write-failure reason, and leaves
/// both links and no temporary file behind.
#[cfg(unix)]
#[test]
fn v13_write_values_refuses_a_two_link_loop_and_keeps_the_links() {
    let dir = tmp_dir("v13-write-loop");
    make_two_link_loop(&dir);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&dir, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(loop_problems(&dir));
    assert!(failures.is_empty(), "V13 write_values:\n{}", failures.join("\n"));
}

/// V13: removeValues reports a two-link loop with the write-failure reason. It is
/// not a silent no-op, and both links and no temporary file are left behind.
#[cfg(unix)]
#[test]
fn v13_remove_values_refuses_a_two_link_loop_and_keeps_the_links() {
    let dir = tmp_dir("v13-remove-loop");
    make_two_link_loop(&dir);
    let result = settings::remove_values(&dir, "fact_extraction", &["gguf"]);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(loop_problems(&dir));
    assert!(failures.is_empty(), "V13 remove_values:\n{}", failures.join("\n"));
}

/// V14: the seeder refuses a 41-link chain (`config.json` and `l1` to `l40`, ending at
/// `other/target.json`). The write follows at most 40 links, so the 41st cannot be
/// reached. The reason is the write-failure reason, the target keeps its bytes, and
/// every link stays a link with no temporary file behind.
#[cfg(unix)]
#[test]
fn v14_seed_refuses_a_41_link_chain_and_keeps_the_target_and_links() {
    let original: &[u8] = br#"{"keep":"1"}"#;
    let chain = make_chain("v14-seed-41", 41, original);
    let default_path = chain.other.join("stats.sqlite");
    let result = seed_as_unit(settings::seed_defaults_if_absent(
        &chain.config,
        default_path.to_str().unwrap(),
    ));
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(refused_chain_problems(&chain, original));
    assert!(failures.is_empty(), "V14 seed:\n{}", failures.join("\n"));
}

/// V14: writeValues refuses a 41-link chain with the write-failure reason, and the
/// target and every link are left as they were.
#[cfg(unix)]
#[test]
fn v14_write_values_refuses_a_41_link_chain_and_keeps_the_target_and_links() {
    let original: &[u8] = br#"{"keep":"1"}"#;
    let chain = make_chain("v14-write-41", 41, original);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&chain.config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(refused_chain_problems(&chain, original));
    assert!(failures.is_empty(), "V14 write_values:\n{}", failures.join("\n"));
}

/// V14: removeValues refuses a 41-link chain with the write-failure reason, rather
/// than treating the unreachable target as nothing to remove. The target and every
/// link are left as they were.
#[cfg(unix)]
#[test]
fn v14_remove_values_refuses_a_41_link_chain_and_keeps_the_target_and_links() {
    let original: &[u8] = br#"{"keep":"1"}"#;
    let chain = make_chain("v14-remove-41", 41, original);
    let result = settings::remove_values(&chain.config, "fact_extraction", &["gguf"]);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(refused_chain_problems(&chain, original));
    assert!(failures.is_empty(), "V14 remove_values:\n{}", failures.join("\n"));
}

/// V15: writeValues through a 33-link chain (`config.json` and `l1` to `l32`, ending at
/// `other/target.json`) adds its key to the target and keeps every other key the target
/// holds. The chain is longer than macOS allows a single path lookup, so the write must
/// follow the links itself. Every link stays a link and no temporary file is left.
#[cfg(unix)]
#[test]
fn v15_write_values_through_a_33_link_chain_keeps_the_target_keys_and_links() {
    let chain = make_chain("v15-write-33", 33, br#"{"daemon":{"other":"x"},"keep":"1"}"#);
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&chain.config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("write_values returned Err({error:?})"));
    }
    if !json_at(&chain.target).is_some_and(|root| {
        root["fact_extraction"]["gguf"].as_str() == Some("/m.gguf")
            && root["daemon"]["other"].as_str() == Some("x")
            && root["keep"].as_str() == Some("1")
    }) {
        failures.push(
            "target.json must hold fact_extraction.gguf = /m.gguf and keep daemon.other = x and keep = 1"
                .to_owned(),
        );
    }
    failures.extend(chain_problems(&chain.config, &chain.names, &chain.target));
    failures.extend(listing_problem(&chain.config, &as_strs(&chain.names)));
    failures.extend(listing_problem(&chain.other, &["target.json"]));
    assert!(failures.is_empty(), "V15 write_values:\n{}", failures.join("\n"));
}

/// V15: the seeder through a 33-link chain writes `daemon.stats_store` into the target
/// and keeps the target's other keys, including `daemon.other` and `keep`. Every link
/// stays a link and no temporary file is left.
#[cfg(unix)]
#[test]
fn v15_seed_through_a_33_link_chain_keeps_the_target_keys_and_links() {
    let chain = make_chain("v15-seed-33", 33, br#"{"daemon":{"other":"x"},"keep":"1"}"#);
    let default_path = chain.other.join("stats.sqlite");
    let default_str = default_path.to_str().unwrap();
    let result = settings::seed_defaults_if_absent(&chain.config, default_str);
    let mut failures: Vec<String> = Vec::new();
    if !matches!(&result, Ok(false)) {
        failures.push(format!("seed_defaults_if_absent returned {result:?}, expected Ok(false)"));
    }
    if !json_at(&chain.target).is_some_and(|root| {
        root["daemon"]["stats_store"].as_str() == Some(default_str)
            && root["daemon"]["other"].as_str() == Some("x")
            && root["keep"].as_str() == Some("1")
    }) {
        failures.push(
            "target.json must gain daemon.stats_store and keep daemon.other = x and keep = 1"
                .to_owned(),
        );
    }
    failures.extend(chain_problems(&chain.config, &chain.names, &chain.target));
    failures.extend(listing_problem(&chain.config, &as_strs(&chain.names)));
    failures.extend(listing_problem(&chain.other, &["target.json"]));
    assert!(failures.is_empty(), "V15 seed:\n{}", failures.join("\n"));
}

/// V15: removeValues through a 33-link chain removes `daemon.other` from the target and
/// keeps `keep`. Every link stays a link and no temporary file is left.
#[cfg(unix)]
#[test]
fn v15_remove_values_through_a_33_link_chain_keeps_the_target_keys_and_links() {
    let chain = make_chain("v15-remove-33", 33, br#"{"daemon":{"other":"x"},"keep":"1"}"#);
    let result = settings::remove_values(&chain.config, "daemon", &["other"]);
    let mut failures: Vec<String> = Vec::new();
    if let Err(error) = &result {
        failures.push(format!("remove_values returned Err({error:?})"));
    }
    if !json_at(&chain.target).is_some_and(|root| {
        root["daemon"]["other"].is_null() && root["keep"].as_str() == Some("1")
    }) {
        failures.push("target.json must lose daemon.other and keep keep = 1".to_owned());
    }
    failures.extend(chain_problems(&chain.config, &chain.names, &chain.target));
    failures.extend(listing_problem(&chain.config, &as_strs(&chain.names)));
    failures.extend(listing_problem(&chain.other, &["target.json"]));
    assert!(failures.is_empty(), "V15 remove_values:\n{}", failures.join("\n"));
}

/// V16: the seeder refuses a `config.json` that links to a directory, with the
/// unreadable reason, and changes nothing.
#[cfg(unix)]
#[test]
fn v16_seed_refuses_a_link_to_a_directory() {
    let (_base, config, other) = config_linked_to_directory("v16-seed-dir");
    let default_path = other.join("stats.sqlite");
    let result = seed_as_unit(settings::seed_defaults_if_absent(
        &config,
        default_path.to_str().unwrap(),
    ));
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, UNREADABLE_REASON));
    failures.extend(link_to_directory_problems(&config, &other));
    assert!(failures.is_empty(), "V16 seed:\n{}", failures.join("\n"));
}

/// V16: writeValues refuses a `config.json` that links to a directory, with the
/// unreadable reason, and changes nothing.
#[cfg(unix)]
#[test]
fn v16_write_values_refuses_a_link_to_a_directory() {
    let (_base, config, other) = config_linked_to_directory("v16-write-dir");
    let values = [("gguf".to_owned(), "/m.gguf".to_owned())];
    let result = settings::write_values(&config, "fact_extraction", &values);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, UNREADABLE_REASON));
    failures.extend(link_to_directory_problems(&config, &other));
    assert!(failures.is_empty(), "V16 write_values:\n{}", failures.join("\n"));
}

/// V16: removeValues refuses a `config.json` that links to a directory, with the
/// unreadable reason, and changes nothing.
#[cfg(unix)]
#[test]
fn v16_remove_values_refuses_a_link_to_a_directory() {
    let (_base, config, other) = config_linked_to_directory("v16-remove-dir");
    let result = settings::remove_values(&config, "fact_extraction", &["gguf"]);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, UNREADABLE_REASON));
    failures.extend(link_to_directory_problems(&config, &other));
    assert!(failures.is_empty(), "V16 remove_values:\n{}", failures.join("\n"));
}

// ── V17-V18: a directory that cannot be searched, and a path through a file ──

/// V17: removeValues refuses a `config.json` in a directory the process cannot search,
/// with the write-failure reason, and changes nothing. Without search permission the
/// lookup of `config.json` fails with EACCES, which is not NotFound, so the write is
/// refused before the file is read.
#[cfg(unix)]
#[test]
fn v17_remove_values_refuses_an_unsearchable_config_directory() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tmp_dir("v17-remove-unsearchable");
    let path = dir.join("config.json");
    let original: &[u8] = br#"{"daemon":{"other":"y","stats_store":"/s"}}"#;
    std::fs::write(&path, original).expect("write config.json");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000))
        .expect("chmod config directory");
    let guard = RestoreMode { path: dir.to_path_buf(), mode: 0o700 };
    // POSIX search permission does not bind root. When `config.json` can still be
    // looked up in the 0o000 directory, the check skips rather than assert a behaviour
    // the environment cannot produce (the same probe-and-skip as V12).
    if std::fs::symlink_metadata(&path).is_ok() {
        eprintln!("skipped: config.json can be looked up in the 0o000 directory (running as root?)");
        guard.restore();
        return;
    }
    let result = settings::remove_values(&dir, "daemon", &["other"]);
    // Restore the mode before the directory is listed or the cleanup runs.
    guard.restore();
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    if std::fs::read(&path).ok().as_deref() != Some(original) {
        failures.push("config.json bytes changed; a refused write must leave them unchanged".to_owned());
    }
    failures.extend(listing_problem(&dir, &["config.json"]));
    assert!(failures.is_empty(), "V17:\n{}", failures.join("\n"));
}

/// V18: removeValues refuses a `config_dir` that is a regular file, with the
/// write-failure reason, and changes nothing. The lookup of `config.json` runs through
/// that file, so it fails with ENOTDIR, which is not NotFound.
#[cfg(unix)]
#[test]
fn v18_remove_values_refuses_a_config_directory_that_is_a_file() {
    let dir = tmp_dir("v18-remove-dir-is-file");
    let plain = dir.join("plain");
    let original: &[u8] = br#"{"daemon":{"other":"y","stats_store":"/s"}}"#;
    std::fs::write(&plain, original).expect("write plain");
    let result = settings::remove_values(&plain, "daemon", &["other"]);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    if std::fs::read(&plain).ok().as_deref() != Some(original) {
        failures.push("plain bytes changed; a refused write must leave them unchanged".to_owned());
    }
    assert!(failures.is_empty(), "V18 directory:\n{}", failures.join("\n"));
}

/// V18: removeValues refuses a `config.json` whose link runs through a regular file.
/// The link names `<base>/plain/target.json`, and `plain` is a file, so the lookup
/// fails with ENOTDIR, which is not NotFound. The link stays a link to the same
/// destination, `plain` keeps its bytes, and no temporary file is left in `conf`.
#[cfg(unix)]
#[test]
fn v18_remove_values_refuses_a_link_through_a_file() {
    let base = tmp_dir("v18-remove-link-through-file");
    let conf = base.join("conf");
    std::fs::create_dir(&conf).expect("create configuration directory");
    let plain = base.join("plain");
    let original: &[u8] = br#"{"daemon":{"other":"y","stats_store":"/s"}}"#;
    std::fs::write(&plain, original).expect("write plain");
    let destination = plain.join("target.json");
    link_config(&conf, &destination);
    let result = settings::remove_values(&conf, "daemon", &["other"]);
    let mut failures: Vec<String> = Vec::new();
    failures.extend(err_prefix_problem(&result, WRITE_FAILED));
    failures.extend(link_problem(&conf.join("config.json"), &destination));
    if std::fs::read(&plain).ok().as_deref() != Some(original) {
        failures.push("plain bytes changed; a refused write must leave them unchanged".to_owned());
    }
    failures.extend(listing_problem(&conf, &["config.json"]));
    assert!(failures.is_empty(), "V18 link:\n{}", failures.join("\n"));
}

// ── writer, remover and the release catalog key ──────────────────────────────

#[test]
fn the_release_catalog_key_reads_its_default_and_writes_through_the_writer() {
    let base = tmp_dir("settings-catalog");
    let dir = base.join("absent");
    assert_eq!(settings::load(&dir).models_release_catalog, settings::DEFAULT_MODELS_RELEASE_CATALOG);
    settings::write_values(&dir, "models", &[("release_catalog".into(), "https://example.test/catalog.json".to_owned())]).unwrap();
    assert_eq!(settings::load(&dir).models_release_catalog, "https://example.test/catalog.json");
}

#[test]
fn write_values_merges_the_keys_in_one_write_and_refuses_a_file_that_is_not_an_object() {
    let dir = tmp_dir("settings-writer");
    let config = dir.join("config.json");
    std::fs::write(&config, r#"{"daemon":{"stats_store":"/s"},"fact_extraction":{"gguf":"/g","x":7},"other":[1]}"#).unwrap();
    settings::write_values(&dir, "fact_extraction", &[("selector_package".into(), "/p".to_owned()), ("gguf".into(), "/h".to_owned())]).unwrap();
    let root = read_config(&dir);
    assert_eq!(root, serde_json::json!({"daemon":{"stats_store":"/s"},
        "fact_extraction":{"gguf":"/h","x":7,"selector_package":"/p"},"other":[1]}));
    for (corrupt, reason) in [
        (&b"[1]"[..], "config.json is not a JSON object"),
        (&b"not json"[..], "config.json is unreadable"),
        (&br#"{"fact_extraction":"text"}"#[..], "config.json fact_extraction is not a JSON object"),
    ] {
        std::fs::write(&config, corrupt).unwrap();
        let error = settings::write_values(&dir, "fact_extraction", &[("judge_package".into(), "/j".to_owned()), ("gguf".into(), "/g".to_owned())]).unwrap_err();
        assert_eq!(error, reason);
        assert_eq!(std::fs::read(&config).unwrap(), corrupt, "a refused write leaves the file unchanged");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file is left behind");
    // Paths are written unescaped (`/`, never `\/`), as serde_json's pretty writer leaves them (SPEC B-20).
    std::fs::write(&config, "{}").unwrap();
    settings::write_values(&dir, "fact_extraction", &[("selector_package".into(), "/a/b".to_owned())]).unwrap();
    let raw = std::fs::read_to_string(&config).unwrap();
    assert!(raw.contains("\"/a/b\""), "B-20: a path is written with its slashes unescaped, got {raw}");
    assert!(!raw.contains("\\/"), "B-20: no path is written with an escaped slash, got {raw}");
}

#[test]
fn remove_values_drops_the_keys_keeps_the_rest_and_refuses_a_file_that_is_not_an_object() {
    let dir = tmp_dir("settings-remover");
    let config = dir.join("config.json");
    std::fs::write(&config, r#"{"daemon":{"stats_store":"/s"},"recall":{"effort":"high","candidate_pick":"legacy"},"fact_extraction":{"judge":"on","gguf":"/g"}}"#).unwrap();
    settings::remove_values(&dir, "recall", &["effort", "candidate_pick"]).unwrap();
    settings::remove_values(&dir, "fact_extraction", &["judge", "threshold_mode"]).unwrap();
    let root = read_config(&dir);
    assert_eq!(root, serde_json::json!({"daemon":{"stats_store":"/s"},"fact_extraction":{"gguf":"/g"}}));
    // Nothing to remove (an absent section or key, or no file) writes nothing.
    let before = std::fs::read(&config).unwrap();
    settings::remove_values(&dir, "recall", &["effort"]).unwrap();
    settings::remove_values(&dir, "fact_extraction", &["judge"]).unwrap();
    assert_eq!(std::fs::read(&config).unwrap(), before);
    let empty = dir.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    settings::remove_values(&empty, "recall", &["effort"]).unwrap();
    assert_eq!(std::fs::read_dir(&empty).unwrap().count(), 0);
    std::fs::remove_dir_all(&empty).unwrap();
    for (corrupt, reason) in [
        (&b"[1]"[..], "config.json is not a JSON object"),
        (&b"not json"[..], "config.json is unreadable"),
        (&br#"{"recall":"text"}"#[..], "config.json recall is not a JSON object"),
    ] {
        std::fs::write(&config, corrupt).unwrap();
        let error = settings::remove_values(&dir, "recall", &["effort"]).unwrap_err();
        assert_eq!(error, reason);
        assert_eq!(std::fs::read(&config).unwrap(), corrupt, "a refused removal leaves the file unchanged");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file is left behind");
}

#[test]
fn a_leftover_worker_executable_key_survives_the_writers_and_the_seeder() {
    let dir = tmp_dir("settings-worker-key");
    let config = dir.join("config.json");
    std::fs::write(&config, r#"{"fact_extraction":{"worker_executable":"/opt/legacy/extract-worker","gguf":"/g","model_version":"v1"}}"#).unwrap();
    settings::write_values(&dir, "fact_extraction", &[("gguf".into(), "/h".to_owned())]).unwrap();
    settings::remove_values(&dir, "fact_extraction", &["model_version"]).unwrap();
    settings::seed_defaults_if_absent(&dir, "/s").unwrap();
    let root = read_config(&dir);
    assert_eq!(root["fact_extraction"]["worker_executable"], "/opt/legacy/extract-worker");
    assert_eq!(root["fact_extraction"]["gguf"], "/h");
    assert!(root["fact_extraction"].get("model_version").is_none());
    assert_eq!(root["daemon"]["stats_store"], "/s");
}

// ── the top-level signal_log keys (R-236) ───────────────────────────────────

/// Both signal-log keys, set to non-empty strings in a well-formed file, are read
/// verbatim into their fields.
#[test]
fn signal_log_keys_well_formed_file_read_both_keys() {
    let dir = tmp_dir("signal-log-well-formed");
    write_config(
        &dir,
        r#"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#,
    );
    let s = settings::load(&dir);
    assert_eq!(
        s.signal_log.as_deref(),
        Some("/tmp/recall-signal.jsonl"),
        "signal_log must be read verbatim from the top-level key"
    );
    assert_eq!(
        s.signal_log_run.as_deref(),
        Some("run-7"),
        "signal_log_run must be read verbatim from the top-level key"
    );
}

/// An empty string under either signal-log key is treated as absent, so both fields
/// are `None`.
#[test]
fn signal_log_keys_empty_string_read_as_absent() {
    let dir = tmp_dir("signal-log-empty");
    write_config(&dir, r#"{"signal_log":"","signal_log_run":""}"#);
    let s = settings::load(&dir);
    assert!(
        s.signal_log.is_none(),
        "an empty signal_log must read as absent, got {:?}",
        s.signal_log
    );
    assert!(
        s.signal_log_run.is_none(),
        "an empty signal_log_run must read as absent, got {:?}",
        s.signal_log_run
    );
}

/// Neither an empty config nor one containing only `daemon.stats_store` sets
/// either signal-log field when both signal-log keys are absent.
#[test]
fn signal_log_keys_absent_read_as_absent() {
    let dir = tmp_dir("signal-log-absent");
    for json in ["{}", r#"{"daemon":{"stats_store":"/tmp/stats.sqlite"}}"#] {
        write_config(&dir, json);
        let s = settings::load(&dir);
        assert!(
            s.signal_log.is_none(),
            "an absent signal_log must read as None from {json}, got {:?}",
            s.signal_log
        );
        assert!(
            s.signal_log_run.is_none(),
            "an absent signal_log_run must read as None from {json}, got {:?}",
            s.signal_log_run
        );
    }
}

/// A non-string value under either signal-log key (a number, a bool) is treated as
/// absent, so both fields are `None`.
#[test]
fn signal_log_keys_non_string_read_as_absent() {
    let dir = tmp_dir("signal-log-non-string");
    write_config(&dir, r#"{"signal_log":42,"signal_log_run":true}"#);
    let s = settings::load(&dir);
    assert!(
        s.signal_log.is_none(),
        "a non-string signal_log must read as None, got {:?}",
        s.signal_log
    );
    assert!(
        s.signal_log_run.is_none(),
        "a non-string signal_log_run must read as None, got {:?}",
        s.signal_log_run
    );
}

/// A `config.json` that begins with a UTF-8 byte-order mark fails the readability
/// rule (B-8a), so the file reads as the defaults and both signal-log fields are
/// `None`, even though the object after the mark carries both keys with values.
#[test]
fn signal_log_keys_bom_file_read_as_absent() {
    let dir = tmp_dir("signal-log-bom");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(
        br#"{"signal_log":"/tmp/recall-signal.jsonl","signal_log_run":"run-7"}"#,
    );
    write_bytes(&dir, &bytes);
    let s = settings::load(&dir);
    assert!(
        s.signal_log.is_none(),
        "a BOM-prefixed config.json must not expose signal_log, got {:?}",
        s.signal_log
    );
    assert!(
        s.signal_log_run.is_none(),
        "a BOM-prefixed config.json must not expose signal_log_run, got {:?}",
        s.signal_log_run
    );
}
