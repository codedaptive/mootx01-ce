use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use persistence_kit::{query_in_chunks, StorageRow};
use super::*;
use crate::drawer_store_inmemory::preferred_drawers;
use crate::fact_derivation_acceptance_source::FactDerivationAcceptancePointer;
use crate::id_binding::storage_id_text;

type RowsById = HashMap<String, StorageRow>;

#[derive(Clone, Copy)]
struct Bound<'a> { result_id: &'a str, work_digest: &'a str, source_digest: &'a str, content_kind: i64 }

enum Verdict<'a> { Drop, Keep, Bound(Bound<'a>) }

impl FactDerivationBindingStore {
    pub fn publish(context: &FactDerivationPublicationContext, facts: &[KGFact],
        source: &FactDerivationSourceGuard, rows: &dyn RowStore) -> Result<(), LocusKitError> {
        if source.content_kind != context.expected_content_kind { return Err(LocusKitError::InvalidContent("source context changed".into())); }
        let digest = raw_digest(source.content.as_bytes());
        for fact in facts {
            if fact.source_drawer_id != source.source_id || fact.source_digest != digest
                || context.result_id.is_empty() || context.source_revision_digest.is_empty() || context.work_key_digest.is_empty() {
                return Err(LocusKitError::InvalidContent("source revision changed".into()));
            }
            rows.upsert("fact_derivation_bindings", std::collections::BTreeMap::from([
                ("id".into(),TypedValue::Text(fact.id.clone())),
                ("result_id".into(),TypedValue::Text(context.result_id.clone())),
                ("source_revision_digest".into(),TypedValue::Text(context.source_revision_digest.clone())),
                ("work_key_digest".into(),TypedValue::Text(context.work_key_digest.clone())),
                ("content_kind".into(),TypedValue::Int(context.expected_content_kind)),
            ]), &["id".into()]).map_err(LocusKitError::Storage)?;
            let marked = rows.update("kg_facts", std::collections::BTreeMap::from([
                ("derivation_result_id".into(), TypedValue::Text(context.result_id.clone()))]),
                &StoragePredicate::Eq(Column::new("kg_facts","id"),TypedValue::Text(fact.id.clone())))
                .map_err(LocusKitError::Storage)?;
            if marked != 1 { return Err(LocusKitError::InvalidContent("missing published fact".into())); }
        }
        Ok(())
    }

    pub fn filter_accepted_fact_derivations(storage: &dyn Storage, store: &dyn DrawerStore,
        facts: Vec<KGFact>) -> Result<Vec<KGFact>, LocusKitError> {
        let source = store.fact_derivation_acceptance_source();
        Self::filter_accepted_fact_derivations_with_acceptance_source(storage, source.as_deref(), facts)
    }

    pub(crate) fn filter_accepted_fact_derivations_with_acceptance_source(storage: &dyn Storage,
        acceptance_source: Option<&dyn FactDerivationAcceptanceSource>,
        facts: Vec<KGFact>) -> Result<Vec<KGFact>, LocusKitError> {
        if facts.is_empty() || !Self::has_protocol_schema_with_acceptance_source(storage, acceptance_source)? { return Ok(facts); }
        let rows = storage.row_store();
        let ids = distinct(facts.iter().map(|fact| fact.id.as_str()));
        let persisted = rows_by(rows.as_ref(), "kg_facts", "id", &ids)?;
        let bindings = rows_by(rows.as_ref(), "fact_derivation_bindings", "id", &ids)?;
        let verdicts: Vec<_> = facts.iter().map(|fact| verdict(fact, &persisted, &bindings)).collect();
        let mut sources = current_sources(rows.as_ref(), &facts, &verdicts)?;
        let mut acceptance = match acceptance_source {
            Some(source) => Acceptance::Source(source, HashMap::new()),
            None => Acceptance::Rows(acceptance_rows(rows.as_ref(), &facts, &verdicts, &sources)?),
        };
        let keep = facts.iter().zip(&verdicts).map(|(fact, verdict)| Ok(match verdict {
            Verdict::Drop => false, Verdict::Keep => true,
            Verdict::Bound(bound) => source_matches(&mut sources, fact, bound)? && acceptance.accepts(*bound)?,
        })).collect::<Result<Vec<_>, LocusKitError>>()?;
        Ok(facts.into_iter().zip(keep).filter_map(|(fact, keep)| keep.then_some(fact)).collect())
    }
}

type Sources<'f> = HashMap<&'f str, Result<(i64, String), LocusKitError>>;
enum Acceptance<'s, 'b> { Source(&'s dyn FactDerivationAcceptanceSource, HashMap<&'b str, Option<FactDerivationAcceptancePointer>>), Rows(RowsById) }
impl<'b> Acceptance<'_, 'b> {
    fn accepts(&mut self, bound: Bound<'b>) -> Result<bool, LocusKitError> {
        Ok(match self {
            Acceptance::Source(source, pointers) => {
                if !pointers.contains_key(bound.work_digest) { pointers.insert(bound.work_digest, source.acceptance_pointer(bound.work_digest)?); }
                pointers[bound.work_digest].as_ref().is_some_and(|pointer|
                    pointer.result_id == bound.result_id && pointer.source_revision_digest == bound.source_digest)
            }
            Acceptance::Rows(pointers) => pointers.get(bound.work_digest).is_some_and(|pointer|
                text_is(pointer, "result_id", bound.result_id) && text_is(pointer, "source_revision_digest", bound.source_digest)),
        })
    }
}

fn verdict<'a>(fact: &KGFact, persisted: &RowsById, bindings: &'a RowsById) -> Verdict<'a> {
    let Some(persisted) = persisted.get(&fact.id) else { return Verdict::Drop; };
    let marker = persisted.get("derivation_result_id");
    let unmarked = matches!(marker, None | Some(TypedValue::Null));
    let Some(binding) = bindings.get(&fact.id) else { return if unmarked { Verdict::Keep } else { Verdict::Drop }; };
    let (Some(TypedValue::Text(result_id)), Some(TypedValue::Text(work_digest)),
        Some(TypedValue::Text(source_digest)), Some(TypedValue::Int(content_kind))) =
        (binding.get("result_id"), binding.get("work_key_digest"),
            binding.get("source_revision_digest"), binding.get("content_kind")) else { return Verdict::Drop; };
    if !unmarked && !matches!(marker, Some(TypedValue::Text(marked)) if marked == result_id) { return Verdict::Drop; }
    Verdict::Bound(Bound { result_id, work_digest, source_digest, content_kind: *content_kind })
}

fn current_sources<'f>(rows: &dyn RowStore, facts: &'f [KGFact], verdicts: &[Verdict]) -> Result<Sources<'f>, LocusKitError> {
    let source_ids = distinct(facts.iter().zip(verdicts)
        .filter(|(_, verdict)| matches!(verdict, Verdict::Bound(_))).map(|(fact, _)| fact.source_drawer_id.as_str()));
    Ok(preferred_drawers(rows, &source_ids)?.into_iter().filter_map(|(id, outcome)| {
        let source = outcome.map(|drawer| drawer.is_fact_extraction_source()
            .then(|| (drawer.content_kind().raw_value(), raw_digest(drawer.content.as_bytes()))));
        source.transpose().map(|source| (id, source))
    }).collect())
}

fn source_matches(sources: &mut Sources, fact: &KGFact, bound: &Bound) -> Result<bool, LocusKitError> {
    let id = fact.source_drawer_id.as_str();
    if sources.get(id).is_some_and(Result::is_err) { if let Some(Err(error)) = sources.remove(id) { return Err(error); } }
    Ok(source_passes(sources, fact, bound))
}

fn source_passes(sources: &Sources, fact: &KGFact, bound: &Bound) -> bool {
    matches!(sources.get(fact.source_drawer_id.as_str()), Some(Ok((kind, digest))) if *kind == bound.content_kind && fact.source_digest == *digest)
}

fn acceptance_rows(rows: &dyn RowStore, facts: &[KGFact], verdicts: &[Verdict], sources: &Sources) -> Result<RowsById, LocusKitError> {
    let digests = distinct(facts.iter().zip(verdicts).filter_map(|(fact, verdict)| match verdict {
        Verdict::Bound(bound) if source_passes(sources, fact, bound) => Some(bound.work_digest), _ => None }));
    rows_by(rows, "derivation_acceptance", "work_key_digest", &digests)
}

fn rows_by(rows: &dyn RowStore, table: &str, column: &str, values: &[&str]) -> Result<RowsById, LocusKitError> {
    let values: Vec<_> = values.iter().map(|value| TypedValue::Text((*value).into())).collect();
    let mut by = RowsById::new();
    for row in query_in_chunks(rows, table, &Column::new(table, column), &values, None).map_err(LocusKitError::Storage)? {
        if let Some(key) = storage_id_text(row.get(column)) { by.entry(key).or_insert(row); }
    }
    Ok(by)
}

fn text_is(row: &StorageRow, column: &str, expected: &str) -> bool {
    matches!(row.get(column), Some(TypedValue::Text(text)) if text == expected)
}

fn distinct<T: Eq + Hash + Clone>(values: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut seen = HashSet::new();
    values.into_iter().filter(|value| seen.insert(value.clone())).collect()
}

fn raw_digest(bytes: &[u8]) -> String {
    substrate_kernel::sha256::hash(bytes).iter().map(|b|format!("{b:02x}")).collect()
}
