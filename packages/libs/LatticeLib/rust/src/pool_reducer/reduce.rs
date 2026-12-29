// pool_reducer/reduce.rs — reduce, the pool-to-table merge entry point.
//
// FILE SIZE: over 150 lines because it is one function.

use super::enumerate_pool_files::enumerate_pool_files;
use super::load_table::load_table;
use super::move_file::move_file;
use super::seed_writable_artifact_if_absent::seed_writable_artifact_if_absent;
use super::write_table::write_table;
use super::{reconcile_writable_artifact, PoolReduceResult, PoolReducerError};
use crate::novel_token_cache::PoolSubmission;
use crate::word_class_table::bundled_table_version;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

// ─── Public entry point ───────────────────────────────────────────────────────

/// Reduces the pool: reads up to `max_files` `pool_*.json` files from `pool_dir`,
/// validates each against the bundled table's version, merges qualifying tokens
/// into the reconciled `table_artifact`, and archives/quarantines each file.
///
/// - `pool_dir`: directory containing `pool_*.json` files (same directory as
///   `LATTICE_POOL_DIR` or the platform default from `default_pool_dir()`).
/// - `table_artifact`: writable `WordClassTable.json` destination. Seeded from
///   the bundled bytes when absent. An artifact with another version is
///   quarantined and reseeded; merges overwrite the artifact.
/// - `now`: ISO 8601 date string (`"YYYY-MM-DD"`) injected for determinism;
///   becomes the new `snapshot_date` when submissions are consumed.
///
/// Returns a `PoolReduceResult`. An absent or empty `pool_dir` consumes and
/// quarantines no submissions, but artifact seeding and reconciliation still run.
pub fn reduce(
    pool_dir: &Path,
    table_artifact: &Path,
    now: &str,
    max_files: usize,
) -> Result<PoolReduceResult, PoolReducerError> {

    // Step 1: Seed an absent writable artifact from the bundled bytes, then
    // reconcile its version. Same-version learning is preserved; a table update
    // quarantines the artifact and discards its learned tokens (S-25), because
    // the artifact has no per-token dates to prove they postdate the snapshot.
    seed_writable_artifact_if_absent(table_artifact)?;
    let quarantine_dir = pool_dir.join("quarantine");
    reconcile_writable_artifact(table_artifact, &quarantine_dir)?;

    // Step 2: Load the reconciled table artifact.
    let mut artifact = load_table(table_artifact)?;
    let bundled_version = bundled_table_version();

    // Build working sets (lowercased for O(1) membership and fast-path
    // consistency with `WordClassTableCache::word_class`).
    let mut noun_set: HashSet<String> = artifact.nouns.iter().map(|s| s.to_lowercase()).collect();
    let mut verb_set: HashSet<String> = artifact.verbs.iter().map(|s| s.to_lowercase()).collect();

    // Step 3: Enumerate pool files.
    let pool_files = enumerate_pool_files(pool_dir)?;

    // No pool files: no merges after the seed/reconciliation above.
    if pool_files.is_empty() {
        return Ok(PoolReduceResult {
            consumed: 0,
            quarantined: 0,
            nouns_added: 0,
            verbs_added: 0,
            skipped: 0,
        });
    }

    // Ensure archive and quarantine directories exist.
    let archive_dir = pool_dir.join("archive");
    fs::create_dir_all(&archive_dir).map_err(|e| {
        PoolReducerError::PoolDirectoryUnreadable(format!(
            "cannot create archive dir: {}",
            e
        ))
    })?;
    fs::create_dir_all(&quarantine_dir).map_err(|e| {
        PoolReducerError::PoolDirectoryUnreadable(format!(
            "cannot create quarantine dir: {}",
            e
        ))
    })?;

    // Step 4: Process files in deterministic order (sorted by file name, which
    // is chronological by the submitter's epoch-ms prefix; oldest wins in dedup
    // ties).
    let mut sorted_files = pool_files;
    sorted_files.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .cmp(b.file_name().unwrap_or_default())
    });

    // Bounded drain: process at most `max_files` of the OLDEST submissions this
    // run. A larger backlog drains over successive runs, so a burst past the cap
    // cannot wedge the drainer. Files beyond the cap stay on disk, untouched, for
    // the next run.
    sorted_files.truncate(max_files);

    // Dedup tracker: first-occurrence wins per lowercased token.
    let mut seen: HashSet<String> = HashSet::new();
    let mut nouns_added = 0usize;
    let mut verbs_added = 0usize;
    let mut skipped = 0usize;
    let mut consumed = 0usize;
    let mut quarantined = 0usize;

    for file_path in &sorted_files {
        // Decode the submission.
        let submission: PoolSubmission = match fs::read(file_path)
            .ok()
            .and_then(|data| serde_json::from_slice::<PoolSubmission>(&data).ok())
        {
            Some(s) => s,
            None => {
                // Malformed JSON: quarantine, never panic.
                eprintln!(
                    "pool reducer: malformed submission {:?} — quarantined",
                    file_path.file_name().unwrap_or_default()
                );
                move_file(file_path, &quarantine_dir);
                quarantined += 1;
                continue;
            }
        };

        // Version gate is pinned to the bundled table, not the writable artifact.
        if submission.table_version != bundled_version {
            eprintln!(
                "pool reducer: version mismatch in {:?} (submission: {}, table: {}) — quarantined",
                file_path.file_name().unwrap_or_default(),
                submission.table_version,
                bundled_version
            );
            move_file(file_path, &quarantine_dir);
            quarantined += 1;
            continue;
        }

        // Merge qualifying entries.
        for entry in &submission.entries {
            let token = entry.token.to_lowercase();

            // Dedup: first-occurrence wins.
            if seen.contains(&token) {
                skipped += 1;
                continue;
            }
            seen.insert(token.clone());

            // Skip table-resident tokens.
            if verb_set.contains(&token) || noun_set.contains(&token) {
                skipped += 1;
                continue;
            }

            match entry.tag.as_str() {
                "NOUN" => {
                    noun_set.insert(token);
                    nouns_added += 1;
                }
                "VERB" => {
                    verb_set.insert(token);
                    verbs_added += 1;
                }
                _ => {
                    skipped += 1;
                }
            }
        }

        move_file(file_path, &archive_dir);
        consumed += 1;
    }

    // Step 5: Write updated artifact if any files were consumed (so
    // snapshot_date advances and the final merged state is persisted).
    if consumed > 0 {
        let mut sorted_nouns: Vec<String> = noun_set.into_iter().collect();
        let mut sorted_verbs: Vec<String> = verb_set.into_iter().collect();
        sorted_nouns.sort();
        sorted_verbs.sort();

        artifact.nouns = sorted_nouns;
        artifact.verbs = sorted_verbs;
        artifact.table_version = bundled_version;
        artifact.snapshot_date = now.to_string();

        write_table(table_artifact, &artifact)?;
    }

    Ok(PoolReduceResult {
        consumed,
        quarantined,
        nouns_added,
        verbs_added,
        skipped,
    })
}
