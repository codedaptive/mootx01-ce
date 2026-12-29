// scan.rs: `scan`, the projected read, classification and optional delete of every counts row.

use super::{
    classify, failure, CorpusCountsUpgradeAction, CorpusCountsUpgradeClassification,
    CorpusCountsUpgradeObservation, CorpusCountsUpgradeReason, CorpusCountsUpgradeReport,
};
use crate::CorpusKitResult;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

const COUNTS: &str = "corpus_provider_counts";
const REFERENCES: &str = "corpus_provider_count_references";
const BASIS: &str = "corpus_provider_basis";

fn key_predicate(table: &str, model: &str, version: &str) -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(table, "model_id"),
            TypedValue::Text(model.into()),
        ),
        StoragePredicate::Eq(
            Column::new(table, "model_version"),
            TypedValue::Text(version.into()),
        ),
    ])
}

pub(super) fn scan(rows: &dyn RowStore, delete: bool) -> CorpusKitResult<CorpusCountsUpgradeReport> {
    // Project only the ownership fields: malformed timestamps and extension values
    // are not decoded or rewritten. Missing required tables fail even in an empty estate.
    let raw = rows
        .query_projected(
            COUNTS,
            &["model_id", "model_version", "counts"],
            None,
            &[],
            None,
            None,
        )
        .map_err(|e| failure("read", "all generations", e))?;
    for table in [REFERENCES, BASIS] {
        rows.count(table, None)
            .map_err(|e| failure("read schema", "all generations", format!("{table}: {e}")))?;
    }
    let mut observations = Vec::with_capacity(raw.len());
    for row in raw {
        let model = match row.get("model_id") {
            Some(TypedValue::Text(s)) => s,
            _ => return Err(failure("read", "all generations", "invalid model_id")),
        };
        let version = match row.get("model_version") {
            Some(TypedValue::Text(s)) => s,
            _ => return Err(failure("read", model, "invalid model_version")),
        };
        let key = format!("{model}@{version}");
        let bytes = match row.get("counts") {
            Some(TypedValue::Blob(b)) => b,
            _ => return Err(failure("read", &key, "invalid counts blob")),
        };
        // COUNT(*) must see every exact-generation reference, even a row whose
        // revision, digest, extension or timestamp a runtime decoder would reject.
        let references = rows
            .count(REFERENCES, Some(&key_predicate(REFERENCES, model, version)))
            .map_err(|e| failure("read references", &key, e))?;
        let basis = rows
            .count(BASIS, Some(&key_predicate(BASIS, model, version)))
            .map_err(|e| failure("read basis", &key, e))?;
        let (mut classification, mut reason) = classify(model, version, bytes);
        let mut action = CorpusCountsUpgradeAction::Unchanged;
        if matches!(
            classification,
            CorpusCountsUpgradeClassification::OwnedRetiredRI
                | CorpusCountsUpgradeClassification::OwnedRetiredLSA
        ) {
            if references != 0 {
                classification = CorpusCountsUpgradeClassification::Mixed;
                reason = CorpusCountsUpgradeReason::ReferencesPresent;
            } else if delete {
                let predicate = key_predicate(COUNTS, model, version);
                let affected = rows
                    .delete(COUNTS, &predicate)
                    .map_err(|e| failure("delete", &key, e))?;
                if affected != 1 {
                    return Err(failure(
                        "affected",
                        &key,
                        format!("expected 1 row, got {affected}"),
                    ));
                }
                let remaining = rows
                    .count(COUNTS, Some(&predicate))
                    .map_err(|e| failure("verify", &key, e))?;
                if remaining != 0 {
                    return Err(failure("verify", &key, "counts row remains"));
                }
                action = CorpusCountsUpgradeAction::Deleted;
            } else {
                action = CorpusCountsUpgradeAction::WouldDelete;
            }
        }
        observations.push(CorpusCountsUpgradeObservation {
            model_id: model.clone(),
            model_version: version.clone(),
            magic_hex: bytes.iter().take(4).map(|b| format!("{b:02x}")).collect(),
            format_version: bytes.get(4).copied(),
            classification,
            reason,
            action,
            reference_count: references,
            retired_basis_row_count: basis,
        });
    }
    observations
        .sort_by(|a, b| (&a.model_id, &a.model_version).cmp(&(&b.model_id, &b.model_version)));
    Ok(CorpusCountsUpgradeReport { observations })
}
