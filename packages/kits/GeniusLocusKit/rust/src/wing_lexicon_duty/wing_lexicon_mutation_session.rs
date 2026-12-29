// WingLexiconMutationSession: collects one transaction's wing-lexicon changes, then folds each wing once.

use std::collections::{BTreeMap, BTreeSet};

use corpus_kit::content::content_digest;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconStore};

/// Collects one transaction's wing-lexicon changes, then folds each wing once.
/// The wing is resolved when the row is written, so a later node move in the
/// same transaction cannot change which wing an earlier change belongs to.
pub(crate) struct WingLexiconMutationSession {
    pub(super) store: std::sync::Arc<WingLexiconStore>,
    /// Per wing id (sorted), the changes in arrival order.
    pub(super) changes: std::sync::Mutex<BTreeMap<String, Vec<WingLexiconChange>>>,
}
impl locus_kit::source_mutation::SourceMutationSession for WingLexiconMutationSession {
    fn observe(&self, before: Option<&persistence_kit::StorageRow>, after: Option<&persistence_kit::StorageRow>,
        rows: &std::sync::Arc<dyn persistence_kit::RowStore>, _now: i64) -> persistence_kit::error::StorageResult<()> {
        use persistence_kit::{StorageRow, TypedValue, RowStore, Column};
        use std::sync::Arc;
        fn text(value: Option<&TypedValue>) -> Option<String> {
            match value { Some(TypedValue::Text(s)) => Some(s.clone()), Some(TypedValue::Uuid(id)) => Some(id.to_string()), _ => None }
        }
        fn integer(value: Option<&TypedValue>) -> i64 {
            match value { Some(TypedValue::Int(n)) | Some(TypedValue::Bitmap(n)) => *n, _ => 0 }
        }
        fn wing(source: Option<&StorageRow>, rows: &Arc<dyn RowStore>) -> persistence_kit::error::StorageResult<Option<String>> {
            let mut id = text(source.and_then(|r| r.get("parent_node_id")));
            let mut seen = BTreeSet::new();
            while let Some(key) = id {
                if !seen.insert(key.to_lowercase()) { break; }
                let Ok(uuid) = uuid::Uuid::parse_str(&key) else { break; };
                // nodes.id is TEXT and may hold either case; the LocusKit id binding
                // matches every spelling as text on every backend (LOCUSKIT_SPEC § ID binding).
                // In-memory equates a Uuid with its uppercase text, so a row held as a Uuid still matches.
                let predicate = locus_kit::id_binding::id_eq(Column::new("nodes", "id"), &uuid);
                let node = rows.query("nodes", Some(&predicate), &[], Some(1), None)?.into_iter().next();
                let Some(node) = node else { return Ok(None); };
                if integer(node.get("depth")) == 1 { return Ok(Some(uuid.to_string())); }
                id = text(node.get("parent_id"));
            }
            Ok(None)
        }
        fn document(source: Option<&StorageRow>) -> Option<WingLexiconDocument> {
            let row = source?;
            if row.get("tombstonedAt").is_some_and(|v| *v != TypedValue::Null) { return None; }
            let bits = integer(row.get("adjectiveBitmap")); let state = bits & 63; let tier = (bits >> 6) & 63;
            if state > 3 || (tier != 0 && tier != 16) { return None; }
            let id = text(row.get("id"))?; let content = text(row.get("content"))?;
            Some(WingLexiconDocument { id, revision: 1, digest: content_digest(&content), text: content, raw_state: state, raw_sensitivity: tier })
        }
        let Some(id) = text(after.and_then(|r| r.get("id"))).or_else(|| text(before.and_then(|r| r.get("id")))) else { return Ok(()); };
        let old_wing = wing(before, rows)?; let new_wing = wing(after, rows)?;
        let old = document(before); let new = document(after);
        let mut changes = self.changes.lock().unwrap();
        for wing_id in [old_wing.as_ref(), new_wing.as_ref()].into_iter().flatten().collect::<BTreeSet<_>>() {
            changes.entry(wing_id.clone()).or_default().push(WingLexiconChange { source_id: id.clone(),
                previous: if old_wing.as_ref() == Some(wing_id) { old.clone() } else { None },
                current: if new_wing.as_ref() == Some(wing_id) { new.clone() } else { None } });
        }
        Ok(())
    }

    /// One `fold_mutations` per wing, in sorted wing order (`now` arrives in
    /// milliseconds; the counts rows store seconds).
    fn finish(&self, rows: &std::sync::Arc<dyn persistence_kit::RowStore>, now: i64) -> persistence_kit::error::StorageResult<()> {
        let changes = std::mem::take(&mut *self.changes.lock().unwrap());
        for (wing_id, batch) in &changes {
            self.store.fold_mutations(wing_id, batch, now / 1000, rows)
                .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })?;
        }
        Ok(())
    }
}
