// `export_dataset_csvs` is one function whose doc comment and body, with the row
// cap it alone reads, together run past 150 lines. Splitting the body would need
// a logic edit, so it stays whole in this file, over the 150-line limit.

use crate::estate_registry::OpenEstate;
use locus_kit::dataset_handle::DatasetHandleContent;
use persistence_kit::types::TypedValue;
use std::path::Path;
use super::escape_vault_csv_field::escape_vault_csv_field;
use super::scan_dataset_notes::scan_dataset_notes;
use super::typed_value_to_csv_text::typed_value_to_csv_text;
use super::vault_sensitivity_to_raw::vault_sensitivity_to_raw;

/// Maximum rows exported per dataset CSV companion file.
/// 1 million rows covers practical real-world datasets in v1. Larger datasets
/// produce truncated CSVs; the handle note still exports correctly.
const DATASET_EXPORT_ROW_CAP: usize = 1_000_000;

/// Write CSV companion files alongside dataset handle notes in the vault.
///
/// Called as a post-step in `launch_export` after `bridge.export()` and
/// the manifest merge complete. For each `.md` note with `contentKind: 7`
/// in its frontmatter, reads the `DatasetHandleContent` from the note body,
/// queries the `DatasetStore` for all rows (capped at `DATASET_EXPORT_ROW_CAP`),
/// and writes `<wing>/<room>/<slug>.csv` beside the handle note.
///
/// ## Sensitivity gate
///
/// Handles with `sensitivity: restricted` or `sensitivity: secret` in their
/// frontmatter have their note exported (by `bridge.export`) but NO companion
/// CSV written. This prevents bulk CSV data from leaving the estate unprotected
/// alongside a sensitive handle note. A notice is emitted to stderr and a
/// warning entry is appended for each skipped handle.
///
/// Non-fatal: individual failures are collected as warnings and included in
/// the response; they do not fail the overall export.
///
/// Returns `(csv_count, warnings)`.
pub(super) fn export_dataset_csvs(vault_path: &Path, open: &OpenEstate) -> (usize, Vec<String>) {
    let mut count = 0usize;
    let mut warnings: Vec<String> = Vec::new();

    // DatasetStore is optional — the estate may not have one.
    let storage = match open.store.storage() {
        Some(s) => s,
        None => {
            warnings.push(
                "vault_export: estate has no DatasetStore — dataset CSVs skipped".to_string(),
            );
            return (0, warnings);
        }
    };
    let dataset_store = match storage.dataset_store() {
        Ok(ds) => ds,
        Err(e) => {
            warnings.push(format!(
                "vault_export: DatasetStore unavailable ({e}) — dataset CSVs skipped"
            ));
            return (0, warnings);
        }
    };

    let dataset_notes = match scan_dataset_notes(vault_path) {
        Ok(v) => v,
        Err(e) => {
            warnings.push(format!(
                "vault_export: dataset note scan failed ({e}) — dataset CSVs skipped"
            ));
            return (0, warnings);
        }
    };

    for (rel_path, frontmatter, body) in &dataset_notes {
        // Sensitivity gate: skip CSV for restricted/secret dataset handles.
        //
        // The .md handle note is already in the vault (written by bridge.export,
        // which applies the bulk-channel tier rules). This gate prevents companion
        // CSV data from riding alongside a sensitive handle note.
        //
        // Behaviour:
        //   - normal / elevated:   note exported AND csv exported (no change)
        //   - restricted / secret: note exported, CSV is SKIPPED with a notice
        //
        // "restricted" and "secret" map to sensitivity tiers excluded from bulk data
        // export. Their CSV content must not leave the estate unprotected.
        let sensitivity_raw = vault_sensitivity_to_raw(
            frontmatter.get("sensitivity").map(|s| s.as_str()),
        );
        if sensitivity_raw >= 32 {
            // 32 = restricted; 48 = secret
            let sens_label = frontmatter
                .get("sensitivity")
                .map(|s| s.as_str())
                .unwrap_or("restricted");
            eprintln!(
                "vault_export: sensitive dataset handle at {} \
                (sensitivity: {}) — note exported, CSV skipped per MX-TAB-SEC-1 A4",
                rel_path, sens_label
            );
            warnings.push(format!(
                "vault_export: {rel_path}: sensitivity={sens_label} — \
                CSV skipped (handle note exported; dataset CSV withheld)"
            ));
            continue;
        }

        let handle_content = match DatasetHandleContent::decode(body.trim()) {
            Ok(c) => c,
            Err(e) => {
                warnings.push(format!(
                    "vault_export: {rel_path} — invalid DatasetHandleContent ({e}); skipped"
                ));
                continue;
            }
        };

        let dataset_id = handle_content.dataset_id;

        // Query rows (capped at DATASET_EXPORT_ROW_CAP).
        let rows = match dataset_store.query_rows(
            dataset_id,
            None,
            &[],
            Some(DATASET_EXPORT_ROW_CAP),
            None,
            None,
        ) {
            Ok(r) => r,
            Err(e) => {
                warnings.push(format!(
                    "vault_export: {rel_path} — query_rows failed ({e}); skipped"
                ));
                continue;
            }
        };

        // Build CSV: header row, then one data row per StorageRow.
        let col_names: Vec<&str> = handle_content.columns.iter().map(|c| c.name.as_str()).collect();
        let mut csv = String::new();

        let header_fields: Vec<String> =
            col_names.iter().map(|n| escape_vault_csv_field(n)).collect();
        csv.push_str(&header_fields.join(","));
        csv.push('\n');

        for row in &rows {
            let data_fields: Vec<String> = col_names
                .iter()
                .map(|col_name| {
                    let v = row.values.get(*col_name).unwrap_or(&TypedValue::Null);
                    escape_vault_csv_field(&typed_value_to_csv_text(v))
                })
                .collect();
            csv.push_str(&data_fields.join(","));
            csv.push('\n');
        }

        // Derive companion CSV path: replace trailing `.md` with `.csv`.
        let csv_rel = if rel_path.ends_with(".md") {
            format!("{}.csv", &rel_path[..rel_path.len() - 3])
        } else {
            format!("{}.csv", rel_path)
        };
        let csv_abs = vault_path.join(&csv_rel);

        if let Err(e) = std::fs::write(&csv_abs, csv.as_bytes()) {
            warnings.push(format!("vault_export: failed to write {csv_rel} ({e})"));
            continue;
        }
        count += 1;
    }

    (count, warnings)
}
