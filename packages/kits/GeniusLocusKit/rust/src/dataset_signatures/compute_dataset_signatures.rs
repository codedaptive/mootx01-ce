// dataset_signatures/compute_dataset_signatures.rs — computes both signature tiers
// for a dataset handle and persists them.

use locus_kit::dataset_handle::DatasetColumnSummary;
use locus_kit::drawer::Drawer;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use persistence_kit::dataset_store::ColumnStats;
use persistence_kit::types::{StorageRow, TypedValue};
use std::collections::HashMap;
use substrate_kernel::sha256::hash as sha256_hash;

use super::{column_signature_preimage, compute_top_k, table_signature_preimage, DATASET_SIGNATURE_TOP_K};

/// Compute and persist layered signatures for a dataset handle.
///
/// Computes a tier-1 table signature (schema + sampled content) and one
/// tier-2 column signature per declared column, then calls
/// `Estate::patch_dataset_handle_signatures_at` to persist both tiers into
/// the handle's `DatasetHandleContent` JSON. Reads no clock.
///
/// - `estate`: The LocusKit estate that owns the dataset handle drawer.
/// - `drawer_id`: Row id of the dataset handle drawer.
/// - `columns`: Column schema summaries at handle-creation time. Sorted
///   ascending by name inside the preimage computation.
/// - `column_stats`: Per-column aggregate statistics keyed by column name.
///   Missing entries are treated as all-zero stats.
/// - `sampled_rows`: Up to `DATASET_SIGNATURE_SAMPLE_SIZE` rows fetched from
///   the dataset table in backend default order.
/// - `now`: Epoch milliseconds, never seconds; stamps the handle's
///   container fingerprint.
pub fn compute_dataset_signatures(
    estate: &Estate,
    drawer_id: &str,
    columns: &[DatasetColumnSummary],
    column_stats: &HashMap<String, ColumnStats>,
    sampled_rows: &[StorageRow],
    now: i64,
) -> Result<Drawer, LocusKitError> {
    // --- Tier 1: table signature ---
    //
    // Preimage: domain tag 0x10 + column schema (sorted by name asc) +
    // sample row count + each sampled row's key-value pairs (keys sorted).
    let table_preimage = table_signature_preimage(columns, sampled_rows);
    let table_sig_bytes = sha256_hash(&table_preimage);
    let table_signature = hex_encode(&table_sig_bytes);

    // --- Tier 2: per-column signatures ---
    //
    // Preimage: domain tag 0x11 + column name + declared type + stats fields
    // (count, distinct_count, null_count, min, max) + top-K most-frequent
    // values from sampled_rows (sorted by canonical bytes asc for determinism).
    let mut col_signatures: HashMap<String, String> = HashMap::new();
    for col in columns {
        let zero_stats = ColumnStats {
            count: 0,
            distinct_count: 0,
            null_count: 0,
            min: TypedValue::Null,
            max: TypedValue::Null,
        };
        let stats = column_stats.get(&col.name).unwrap_or(&zero_stats);
        let top_k = compute_top_k(&col.name, sampled_rows, DATASET_SIGNATURE_TOP_K);
        let col_preimage =
            column_signature_preimage(&col.name, &col.data_type, stats, &top_k);
        let col_sig_bytes = sha256_hash(&col_preimage);
        col_signatures.insert(col.name.clone(), hex_encode(&col_sig_bytes));
    }

    estate.patch_dataset_handle_signatures_at(drawer_id, &table_signature, col_signatures, now)
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
