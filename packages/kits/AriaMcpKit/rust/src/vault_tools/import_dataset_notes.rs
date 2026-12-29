// `import_dataset_notes` is one function body longer than 150 lines. Splitting it would
// need a logic edit, so it stays whole in this file, over the 150-line limit.

use genius_locus_kit::dataset_signatures::DATASET_SIGNATURE_SAMPLE_SIZE;
use locus_kit::dataset_handle::{DatasetColumnSummary, DatasetHandleContent};
use persistence_kit::dataset_store::{ColumnStats, DatasetSchema};
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::types::{ColumnType, TypedValue};
use persistence_kit::validate_sql_identifier;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use super::column_type_from_label::column_type_from_label;
use super::parse_vault_csv_cell::parse_vault_csv_cell;
use super::parse_vault_csv_record::parse_vault_csv_record;
use super::split_vault_csv_lines::split_vault_csv_lines;
use super::vault_sensitivity_to_raw::vault_sensitivity_to_raw;

/// CSV file size cap for dataset import from vault.
/// 100 MiB = 104,857,600 bytes.
const VAULT_CSV_SIZE_CAP_BYTES: u64 = 100 * 1_048_576;

/// Import dataset handle notes from the vault through GLK's filing seam.
///
/// For each `(rel_path, frontmatter, body)` dataset note triple:
///   1. Decode `DatasetHandleContent` from the note body JSON.
///   2. Locate the companion `.csv` file at the same path with `.csv` extension.
///   3. Parse the CSV using column types from the handle content.
///   4. Call `EstateCoordinator::file_dataset` for create, append, rollback,
///      and typed handle capture.
///   5. Compute signatures non-fatally (reports "pending" on failure).
///
/// This is the same code path as `moot_file_dataset` for the CSV→handle flow.
#[allow(clippy::too_many_arguments)]
pub(super) fn import_dataset_notes(
    vault_path: &Path,
    dataset_notes: &[(String, HashMap<String, String>, String)],
    dataset_store: &dyn persistence_kit::dataset_store::DatasetStore,
    coord: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    now_ms: i64,
    warnings: &mut Vec<String>,
) -> usize {
    let mut imported = 0usize;

    for (rel_path, frontmatter, body) in dataset_notes {
        // --- Decode DatasetHandleContent ---
        let handle_content = match DatasetHandleContent::decode(body.trim()) {
            Ok(c) => c,
            Err(e) => {
                warnings.push(format!(
                    "vault_import: {rel_path} — invalid DatasetHandleContent ({e}); skipped"
                ));
                continue;
            }
        };

        let dataset_id = handle_content.dataset_id;

        // --- Build column schema from DatasetHandleContent ---
        // DatasetHandleContent.columns already carries the correct data_type labels
        // ("INT", "FLOAT", "TEXT", "BOOL") from original handle creation.
        let col_types: Vec<(String, ColumnType)> = handle_content
            .columns
            .iter()
            .map(|c| (c.name.clone(), column_type_from_label(&c.data_type)))
            .collect();

        // Validate column identifiers BEFORE any DDL (mirrors moot_file_dataset).
        let mut valid = true;
        for (col_name, _) in &col_types {
            if let Err(e) = validate_sql_identifier(col_name) {
                warnings.push(format!(
                    "vault_import: {rel_path} — invalid column identifier '{col_name}' ({e}); skipped"
                ));
                valid = false;
                break;
            }
        }
        if !valid {
            continue;
        }

        let schema = DatasetSchema {
            columns: col_types
                .iter()
                .map(|(name, ct)| ColumnDeclaration::new(name.clone(), *ct))
                .collect(),
            primary_key_column: None,
        };

        // --- Locate and read companion CSV ---
        let csv_rel = if rel_path.ends_with(".md") {
            format!("{}.csv", &rel_path[..rel_path.len() - 3])
        } else {
            format!("{}.csv", rel_path)
        };
        let csv_abs = vault_path.join(&csv_rel);

        // Size-cap check before reading.
        let csv_size = match std::fs::metadata(&csv_abs).map(|m| m.len()) {
            Ok(sz) => sz,
            Err(_) => {
                // No companion CSV: there is no data to import. The note was
                // exported without a backing table, or the CSV was deleted, and
                // a handle import without data is not useful.
                warnings.push(format!(
                    "vault_import: {rel_path} — no companion CSV at {csv_rel}; skipped"
                ));
                continue;
            }
        };
        if csv_size > VAULT_CSV_SIZE_CAP_BYTES {
            warnings.push(format!(
                "vault_import: {csv_rel} exceeds {} MiB size cap; skipped",
                VAULT_CSV_SIZE_CAP_BYTES / 1_048_576
            ));
            continue;
        }

        let csv_content = match std::fs::read_to_string(&csv_abs) {
            Ok(c) => c,
            Err(e) => {
                warnings.push(format!(
                    "vault_import: failed to read {csv_rel} ({e}); skipped"
                ));
                continue;
            }
        };

        // --- Parse CSV ---
        let lines = split_vault_csv_lines(&csv_content);
        if lines.is_empty() {
            warnings.push(format!(
                "vault_import: {csv_rel} is empty; skipped"
            ));
            continue;
        }

        // Header: map column name → field index.
        let header_fields = parse_vault_csv_record(&lines[0]);
        let col_index: HashMap<String, usize> = header_fields
            .iter()
            .enumerate()
            .map(|(i, name)| (name.clone(), i))
            .collect();

        let mut typed_rows: Vec<BTreeMap<String, TypedValue>> =
            Vec::with_capacity(lines.len().saturating_sub(1));
        for line in lines.iter().skip(1) {
            let fields = parse_vault_csv_record(line);
            let mut row = BTreeMap::new();
            for (col_name, col_type) in &col_types {
                let cell = col_index
                    .get(col_name)
                    .and_then(|&i| fields.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or("");
                row.insert(col_name.clone(), parse_vault_csv_cell(cell, *col_type));
            }
            typed_rows.push(row);
        }

        // --- File backend table and typed handle through GLK ---
        let sensitivity_raw = vault_sensitivity_to_raw(
            frontmatter.get("sensitivity").map(|s| s.as_str()),
        );
        let wing_opt = frontmatter.get("wing").map(|s| s.as_str());
        let room = frontmatter
            .get("room")
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Datasets");
        let udc = frontmatter
            .get("udc")
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("000");

        // column_summaries cloned from DatasetHandleContent — preserves the
        // original data_type labels for signature parity.
        let column_summaries: Vec<DatasetColumnSummary> = handle_content.columns.clone();

        let drawer = match coord.file_dataset(
            handle, dataset_id, &schema, &typed_rows, column_summaries.clone(),
            &handle_content.source_description, wing_opt, room,
            "aria-mcp-vault-import", sensitivity_raw, udc, now_ms,
        ) {
            Ok(d) => d,
            Err(genius_locus_kit::DatasetFilingError::StorageUnavailable(e)) => {
                warnings.push(format!("vault_import: {rel_path} — no DatasetStore ({e}); skipped"));
                continue;
            }
            Err(genius_locus_kit::DatasetFilingError::CreateFailed(e)) => {
                warnings.push(format!("vault_import: {rel_path} — create_dataset failed ({e}); skipped"));
                continue;
            }
            Err(genius_locus_kit::DatasetFilingError::AppendFailed(e)) => {
                warnings.push(format!("vault_import: {rel_path} — append_rows failed ({e}); table dropped"));
                continue;
            }
            Err(genius_locus_kit::DatasetFilingError::HandleFailed(e)) => {
                warnings.push(format!("vault_import: {rel_path} — capture_dataset_handle failed ({e}); table dropped"));
                continue;
            }
        };

        // --- Signatures: non-fatal ---
        // Sample rows, gather column stats, patch the handle drawer.
        // Failure is non-fatal: the dataset and handle are already committed, so
        // the table still counts as imported and the error becomes a
        // "signatures pending" warning, as in Swift's `VaultTools`.
        let signatures: Result<_, String> = (|| {
            let sampled = dataset_store
                .query_rows(
                    dataset_id,
                    None,
                    &[],
                    Some(DATASET_SIGNATURE_SAMPLE_SIZE),
                    None,
                    None,
                )
                .map_err(|e| e.to_string())?;
            let mut stats: HashMap<String, ColumnStats> = HashMap::new();
            for col in &schema.columns {
                let s = dataset_store
                    .column_stats(dataset_id, &col.name)
                    .map_err(|e| e.to_string())?;
                stats.insert(col.name.clone(), s);
            }
            coord.compute_dataset_signatures_at(handle, &drawer.id, &column_summaries, &stats, &sampled, now_ms)
                .map_err(|error| format!("{error:?}"))
        })();
        if let Err(e) = signatures {
            warnings.push(format!("vault_import: {rel_path}: signatures pending ({e})"));
        }

        imported += 1;
    }

    imported
}
