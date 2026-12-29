use super::*;

impl Estate {
    pub fn query_facts(&self, query: &FactQuery, coverage: Option<&dyn FactCoverageResolver>)
        -> Result<FactQueryPage, crate::error::LocusKitError> {
        use crate::fact_enumeration::FactCanonicalValueStore;
        if query.limit == 0 || query.limit > 1000 || query.predicate_ids.is_empty()
            || query.catalog_id != "fact-shapes-development-v1" {
            return Err(crate::error::LocusKitError::InvalidContent("invalid bounded catalog fact query".into()));
        }
        if query.template_mask.is_some_and(|mask| mask <= 0) {
            return Err(crate::error::LocusKitError::InvalidContent("template mask must be positive".into()));
        }
        let all = self.all_kg_facts_including_retired()?;
        let all_drawers = self.store.all_drawers()?;
        let storage = self.store.storage().ok_or_else(|| crate::error::LocusKitError::DatabaseUnavailable("fact enumeration requires row storage".into()))?;
        let row_store = storage.row_store();
        let canonical = FactCanonicalValueStore::values(row_store.as_ref(), &all.iter().map(|f| f.id.clone()).collect::<Vec<_>>())?;
        let allowed: Option<BTreeSet<String>> = match &query.scope {
            FactSourceScope::Estate => None,
            FactSourceScope::SourceIDs(ids) => Some(ids.iter().cloned().collect()),
        };
        let mut candidates: Vec<(KGFact, KGFactCanonicalValue, Drawer)> = Vec::new();
        for fact in all.iter().cloned() {
            if fact.source_drawer_id.is_empty() || allowed.as_ref().is_some_and(|ids| !ids.contains(&fact.source_drawer_id)) { continue; }
            let Some(source) = self.store.get_drawer(&fact.source_drawer_id)? else { continue; };
            let source_state_raw = source.adjective_bitmap & 63;
            // Superseded is its own state; a currently believed raw is Current; an
            // undeclared raw reads as rejected and is not a source.
            let source_state = if source_state_raw == crate::adjectives::State::Superseded.raw_value() { FactSourceState::Superseded }
                else if declared_state_raws::is_currently_believed(source_state_raw) { FactSourceState::Current } else { continue; };
            if source.tombstoned_at.is_some() || !query.source_states.contains(&source_state)
                || fact.source_digest != substrate_kernel::sha256::hash(source.content.as_bytes()).iter().map(|b|format!("{b:02x}")).collect::<String>()
                || !declared_state_raws::is_currently_believed(fact.adjective_bitmap & 63) { continue; }
            let Some(value) = canonical.get(&fact.id) else { continue; };
            if !valid_saved_attribution(value, &fact, &source.content) { continue; }
            let assertion = format!("{:?}", fact.assertion_kind()).to_lowercase();
            if value.catalog_id != query.catalog_id || query.shape_id.as_ref().is_some_and(|s| s != &value.shape_id)
                || !query.predicate_ids.contains(&value.predicate_id)
                || query.subject.as_ref().is_some_and(|s| s != &fact.subject)
                || !query.assertion_kinds.contains(&assertion)
                || !query.polarities.contains(&value.polarity) || !query.modalities.contains(&value.modality) { continue; }
            if query.exportable_facts_only && fact.exportability() != crate::adjectives::AdjectiveExportability::Public { continue; }
            if query.max_fact_sensitivity.is_some_and(|ceiling| fact.adjective_sensitivity().raw_value() > ceiling) { continue; }
            if query.object.as_ref().is_some_and(|v| v != &fact.object)
                || query.predicate.as_ref().is_some_and(|v| v != &fact.predicate)
                || query.template_mask.is_some_and(|mask| fact.template_bitmap & mask == 0)
                || query.review_state.is_some_and(|state| !state.contains(&fact))
                || query.event_after.is_some_and(|after| fact.filed_at < after)
                || query.event_before.is_some_and(|before| fact.filed_at > before) { continue; }
            if let Some(text) = &query.text_query {
                let lower = text.to_lowercase();
                if !fact.subject.to_lowercase().contains(&lower)
                    && !fact.predicate.to_lowercase().contains(&lower)
                    && !fact.object.to_lowercase().contains(&lower) { continue; }
            }
            candidates.push((fact, value.clone(), source));
        }
        candidates.sort_by(|a,b| (&a.0.source_drawer_id,&a.0.id).cmp(&(&b.0.source_drawer_id,&b.0.id)));
        // A review-state query's membership moves when a fact is accepted, so its
        // revision also binds each fact's operational bitmap. Other queries keep
        // the revision they always had.
        let mut snapshot_rows = all.iter().map(|f| {
            let row = format!("f:{}:{}:{}:{}", f.id, f.source_digest, f.adjective_bitmap, f.filed_at);
            if query.review_state.is_some() { format!("{row}:{}", f.operational_bitmap) } else { row }
        }).collect::<Vec<_>>();
        snapshot_rows.extend(all_drawers.iter().map(|d| format!("d:{}:{}:{}:{}:{}:{}", d.id, d.lineage_id,
            recordsafe_digest(&d.content), d.adjective_bitmap, d.filed_at, d.tombstoned_at.unwrap_or(-1))));
        snapshot_rows.sort();
        let snapshot_basis = snapshot_rows.join("\n");
        let snapshot_revision = hash(snapshot_basis.as_bytes());
        #[derive(Serialize)]
        #[serde(rename_all="camelCase")]
        struct Filter<'a> {
            catalog_id: &'a str, shape_id: &'a Option<String>, predicate_ids: Vec<&'a str>,
            subject: &'a Option<String>, text_query: &'a Option<String>,
            max_fact_sensitivity: Option<i64>, exportable_facts_only: bool, object: &'a Option<String>, predicate: &'a Option<String>,
            // Omitted when absent, matching the Swift cursor filter, so cursors issued
            // before the template mask existed still match.
            #[serde(skip_serializing_if="Option::is_none")] template_mask: Option<i64>,
            // Omitted when absent for the same reason.
            #[serde(skip_serializing_if="Option::is_none")] review_state: Option<KGFactReviewState>,
            // The event-time window bounds; omitted when absent for the same reason.
            #[serde(skip_serializing_if="Option::is_none")] event_after_millis: Option<i64>,
            #[serde(skip_serializing_if="Option::is_none")] event_before_millis: Option<i64>,
            scope: &'a FactSourceScope,
            source_states: &'a BTreeSet<FactSourceState>, assertion_kinds: &'a BTreeSet<String>,
            polarities: &'a BTreeSet<String>, modalities: &'a BTreeSet<String>, limit: usize,
        }
        let mut predicate_ids = query.predicate_ids.iter().map(String::as_str).collect::<Vec<_>>();
        predicate_ids.sort_unstable();
        let filter_bytes = serde_json::to_vec(&Filter { catalog_id: &query.catalog_id, shape_id: &query.shape_id,
            predicate_ids, subject: &query.subject, text_query: &query.text_query,
            max_fact_sensitivity: query.max_fact_sensitivity, exportable_facts_only: query.exportable_facts_only, object: &query.object, predicate: &query.predicate,
            template_mask: query.template_mask, review_state: query.review_state,
            event_after_millis: query.event_after, event_before_millis: query.event_before, scope: &query.scope, source_states: &query.source_states,
            assertion_kinds: &query.assertion_kinds, polarities: &query.polarities, modalities: &query.modalities,
            limit: query.limit }).unwrap_or_default();
        let filter_digest = hash(&filter_bytes);
        let mut start = 0;
        if let Some(token) = &query.cursor {
            let Some(cursor) = decode_cursor(token) else { return Err(crate::error::LocusKitError::InvalidContent("invalid fact cursor".into())); };
            if cursor.filter_digest != filter_digest { return Err(crate::error::LocusKitError::InvalidContent("fact cursor does not match query".into())); }
            if cursor.snapshot_revision != snapshot_revision { return Err(crate::error::LocusKitError::InvalidContent("fact cursor expired after source change".into())); }
            start = candidates.iter().position(|(f,_,_)| (&f.source_drawer_id,&f.id) > (&cursor.last_source_id,&cursor.last_fact_id))
                .ok_or_else(|| crate::error::LocusKitError::InvalidContent("fact cursor position is invalid".into()))?;
        }
        let end = (start + query.limit).min(candidates.len());
        let mut records = Vec::new();
        for (fact, value, source) in candidates[start..end].iter().cloned() {
            let later = all_drawers.iter().filter(|d| d.lineage_id == source.lineage_id && d.filed_at > source.filed_at
                && (declared_state_raws::is_currently_believed(d.adjective_bitmap & 63)
                    || d.adjective_bitmap & 63 == crate::adjectives::State::Superseded.raw_value())
                && d.tombstoned_at.is_none()
                && (allowed.as_ref().map_or(true, |ids| ids.contains(&d.id))))
                .map(|d| d.id.clone()).collect::<Vec<_>>();
            let evidence_available = evidence_is_exact(&fact, &source.content);
            records.push(FactQueryRecord { fact, canonical_value: value,
                source: FactSourceContext { source_id: source.id, source_revision: recordsafe_digest(&source.content),
                    current_state: if source.adjective_bitmap & 63 == crate::adjectives::State::Superseded.raw_value() { FactSourceState::Superseded } else { FactSourceState::Current },
                    visible_successor_ids: later, source_timestamp: source.filed_at, evidence_available } });
        }
        let next_cursor = if end < candidates.len() && end > start {
            let last = &candidates[end-1].0;
            Some(encode_cursor(&Cursor { filter_digest, snapshot_revision: snapshot_revision.clone(), last_source_id: last.source_drawer_id.clone(), last_fact_id: last.id.clone() }))
        } else { None };
        let coverage = coverage.map(|r| r.resolve(query).map_err(crate::error::LocusKitError::InvalidContent))
            .transpose()?.unwrap_or_else(FactCoverage::unavailable);
        Ok(FactQueryPage { facts: records, enumeration_complete: next_cursor.is_none(), next_cursor, coverage, snapshot_revision })
    }
}

fn evidence_is_exact(fact: &KGFact, source: &str) -> bool {
    if fact.evidence_start < 0 || fact.evidence_end <= fact.evidence_start
        || fact.evidence_start_utf8_byte < 0 || fact.evidence_end_utf8_byte <= fact.evidence_start_utf8_byte
        || fact.source_digest != recordsafe_digest(source) { return false; }
    let start = fact.evidence_start as usize;
    let end = fact.evidence_end as usize;
    let chars = source.chars().collect::<Vec<_>>();
    if end > chars.len() { return false; }
    let prefix = chars[..start].iter().collect::<String>();
    let quote = chars[start..end].iter().collect::<String>();
    prefix.len() == fact.evidence_start_utf8_byte as usize
        && prefix.len() + quote.len() == fact.evidence_end_utf8_byte as usize
        && quote == fact.evidence_quote
}
