// replace_units.rs: `CorpusContentEngine` `replace_units` and `unit_keys`.

use super::*;

impl CorpusContentEngine {
    /// Compute the record's index units under the configured policy,
    /// replacing durable passage rows and deleting STALE derived keys by
    /// exact key. Returns (key, lexical_text, dense_composition_text) triples.
    ///
    /// The lexical text is used for BM25 keyword tokenisation; the dense text
    /// (when Some) is what embed_pair embeds for both vector lanes. A
    /// whole-content unit always carries Some(effective_dense_text), so its
    /// vectors never embed the ssc_facts supplement the lexical text holds.
    /// Passage sub-spans are always lexical-only (dense = None) because sub-span
    /// splitting on an alternative representation is semantically undefined and
    /// passage indexing is a standalone-only feature that GLK never uses.
    pub(super) fn replace_units(
        &self,
        record: &CorpusContentRecord,
    ) -> CorpusKitResult<Vec<(String, String, Option<String>)>> {
        let mut stale_keys = self.unit_keys(&record.id)?;

        let units: Vec<(String, String, Option<String>)> = match self.configuration.index_unit() {
            CorpusIndexUnitPolicy::WholeContent => {
                // The vectors embed effective_dense_text (dense composition
                // text when supplied, else the verbatim text), never the
                // ssc_facts supplement. Lexical text = verbatim + the
                // supplement (`lexical_index_text`): the supplement affects
                // BM25 TOKENISATION only; the canonical record text is
                // unmodified and remains the payload.
                vec![(
                    record.id.clone(),
                    lexical_index_text(record),
                    Some(record.effective_dense_text().to_owned()),
                )]
            }
            #[cfg(feature = "standalone-passages")]
            CorpusIndexUnitPolicy::TokenWindows {
                window_tokens,
                overlap_tokens,
            } => {
                let ranges = passage_ranges(&record.text, window_tokens, overlap_tokens);
                let bytes = record.text.as_bytes();
                // Passage sub-spans are lexical-only (None dense text):
                // sub-span splitting on dense_composition_text is not supported.
                let units: Vec<(String, String, Option<String>)> = ranges
                    .iter()
                    .map(|(start, length)| {
                        let key = passage_key(&record.id, record.revision, *start, *length);
                        let text =
                            String::from_utf8_lossy(&bytes[*start..*start + *length]).into_owned();
                        (key, text, None)
                    })
                    .collect();
                // Replace the durable passage-range rows for this content.
                self.storage
                    .row_store()
                    .delete(
                        "corpus_passages",
                        &StoragePredicate::Eq(
                            Column::new("corpus_passages", "content_id"),
                            TypedValue::Text(record.id.clone()),
                        ),
                    )
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                for ((key, _, _), (start, length)) in units.iter().zip(ranges.iter()) {
                    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                    values.insert("passage_id".into(), TypedValue::Text(key.clone()));
                    values.insert("content_id".into(), TypedValue::Text(record.id.clone()));
                    values.insert("revision".into(), TypedValue::Int(record.revision));
                    values.insert("digest".into(), TypedValue::Text(record.digest.clone()));
                    values.insert("utf8_start".into(), TypedValue::Int(*start as i64));
                    values.insert("utf8_length".into(), TypedValue::Int(*length as i64));
                    values.insert(
                        "policy_fingerprint".into(),
                        TypedValue::Text(crate::index_configuration_store::policy_fingerprint(
                            self.configuration.index_unit(),
                        )),
                    );
                    self.storage
                        .row_store()
                        .insert("corpus_passages", values)
                        .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
                }
                units
            }
        };

        let fresh: BTreeSet<&String> = units.iter().map(|(k, _, _)| k).collect();
        stale_keys.retain(|k| !fresh.contains(k));
        if !stale_keys.is_empty() {
            let shared = self.shared_representation_families()?;
            self.delete_derived_rows(&stale_keys, &shared)?;
        }
        Ok(units)
    }

    /// Every derived-row key currently attributable to `id`.
    pub(super) fn unit_keys(&self, id: &str) -> CorpusKitResult<BTreeSet<String>> {
        let mut keys: BTreeSet<String> = BTreeSet::new();
        keys.insert(id.to_string());
        #[cfg(feature = "standalone-passages")]
        if matches!(
            self.configuration.index_unit(),
            CorpusIndexUnitPolicy::TokenWindows { .. }
        ) {
            let rows = self
                .storage
                .row_store()
                .query(
                    "corpus_passages",
                    Some(&StoragePredicate::Eq(
                        Column::new("corpus_passages", "content_id"),
                        TypedValue::Text(id.to_string()),
                    )),
                    &[],
                    None,
                    None,
                )
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            for row in &rows {
                if let Some(TypedValue::Text(passage_id)) = row.get("passage_id") {
                    keys.insert(passage_id.clone());
                }
            }
        }
        Ok(keys)
    }
}
