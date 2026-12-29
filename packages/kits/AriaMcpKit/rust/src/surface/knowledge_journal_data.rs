//! `knowledge_journal_data`: the wire data of a knowledge-journal result, with
//! the JSON forms of its facts, connections and journal entries.

use super::*;

pub(super) fn knowledge_journal_data(result: crate::v2::knowledge_journal::V2KnowledgeJournalResult) -> serde_json::Value {
    use crate::v2::knowledge_journal::V2KnowledgeJournalResult;
    match result {
        V2KnowledgeJournalResult::Tunnels(edges) => json!({
            "edges": edges.into_iter().map(knowledge_tunnel_json).collect::<Vec<_>>()
        }),
        V2KnowledgeJournalResult::Fact(fact) => knowledge_fact_json(fact),
        V2KnowledgeJournalResult::Facts(facts) => json!({
            "facts": facts.into_iter().map(knowledge_fact_json).collect::<Vec<_>>()
        }),
        V2KnowledgeJournalResult::CanonicalFacts(page) => canonical_fact_page_json(page),
        V2KnowledgeJournalResult::Retired { fact_id } => json!({
            "fact_id": fact_id.hyphenated().to_string()
        }),
        V2KnowledgeJournalResult::Reviewed { fact_id, decision } => json!({
            "fact_id": fact_id.hyphenated().to_string(), "decision": decision.as_str()
        }),
        V2KnowledgeJournalResult::JournalEntry(entry) => knowledge_journal_entry_json(entry),
        V2KnowledgeJournalResult::JournalEntries(entries) => json!({
            "entries": entries.into_iter().map(knowledge_journal_entry_json).collect::<Vec<_>>()
        }),
    }
}

fn canonical_fact_page_json(page: locus_kit::fact_query::FactQueryPage) -> serde_json::Value {
    let facts = page.facts.into_iter().map(|record| {
        let fact = record.fact;
        let value = record.canonical_value;
        let source = record.source;
        let canonical_id = |id: &str| uuid::Uuid::parse_str(id).map(|v| v.to_string()).unwrap_or_else(|_| id.to_owned());
        let mut canonical = json!({
            "catalogID": value.catalog_id, "catalogDigest": value.catalog_digest,
            "shapeID": value.shape_id, "predicateID": value.predicate_id,
            "valueType": value.value_type, "normalizedValue": value.normalized_value,
            "assertionKind": fact.assertion_kind().raw_value(), "polarity": value.polarity,
            "modality": value.modality, "payloadVersion": value.payload_version,
        });
        if let Some(precision) = value.temporal_precision { canonical["temporalPrecision"] = json!(precision); }
        if let Some(attribution) = value.attribution { canonical["attribution"] = json!(attribution); }
        if let Some(payload) = value.template_payload { canonical["templatePayload"] = json!(payload); }
        json!({
            "fact_id": canonical_id(&fact.id), "subject": fact.subject, "predicate": fact.predicate,
            "object": fact.object, "source_memory_id": canonical_id(&fact.source_drawer_id),
            "event_time": epoch_millis_to_rfc3339(fact.filed_at),
            "state": format!("{:?}", fact.state()).to_lowercase(),
            "evidence_quote": fact.evidence_quote,
            // Always emitted (contract 2.0.0 C17): the review UI lists provisional facts.
            "provisional": fact.is_provisional(),
            "canonicalValue": canonical,
            "sourceContext": {
                "sourceID": canonical_id(&source.source_id), "sourceRevision": source.source_revision,
                "currentState": source.current_state,
                "visibleSuccessorIDs": source.visible_successor_ids.iter().map(|id| canonical_id(id)).collect::<Vec<_>>(),
                "sourceTimestamp": epoch_millis_to_rfc3339(source.source_timestamp),
                "evidenceAvailable": source.evidence_available,
            },
            "evidence": { "quote": fact.evidence_quote, "startUTF8Byte": fact.evidence_start_utf8_byte,
                "endUTF8Byte": fact.evidence_end_utf8_byte },
        })
    }).collect::<Vec<_>>();
    json!({ "facts": facts, "nextCursor": page.next_cursor, "enumerationComplete": page.enumeration_complete,
        "coverage": page.coverage, "snapshotRevision": page.snapshot_revision })
}

fn knowledge_tunnel_json(tunnel: crate::v2::knowledge_journal::V2KnowledgeTunnel) -> serde_json::Value {
    let mut value = json!({
        "tunnel_id": tunnel.tunnel_id.hyphenated().to_string(),
        "kind": tunnel.kind,
        "lifecycle": tunnel.lifecycle,
    });
    let object = value.as_object_mut().expect("fixed tunnel object");
    if let Some(from_id) = tunnel.from_id { object.insert("from_id".to_owned(), json!(from_id.hyphenated().to_string())); }
    if let Some(to_id) = tunnel.to_id { object.insert("to_id".to_owned(), json!(to_id.hyphenated().to_string())); }
    value
}

// The stored value's JSON form is the public wire shape.
fn canonical_value_json(value: locus_kit::fact_query::KGFactCanonicalValue) -> serde_json::Value {
    // Serializing this type cannot fail: string keys only, and a non-finite
    // confidence becomes null rather than an error.
    serde_json::to_value(value).unwrap_or(serde_json::Value::Null)
}

fn knowledge_fact_json(fact: crate::v2::knowledge_journal::V2KnowledgeFact) -> serde_json::Value {
    let mut value = json!({
        "fact_id": fact.fact_id.hyphenated().to_string(),
        "subject": fact.subject,
        "predicate": fact.predicate,
        "object": fact.object,
        "event_time": epoch_millis_to_rfc3339(fact.event_time_millis),
        "state": fact.state,
        // Always emitted (contract 2.0.0 C17): a caller that cannot see it cannot
        // tell an accepted fact from one awaiting review.
        "provisional": fact.provisional,
    });
    let object = value.as_object_mut().expect("fixed fact object");
    if let Some(source_memory_id) = fact.source_memory_id {
        object.insert("source_memory_id".to_owned(), json!(source_memory_id.hyphenated().to_string()));
    }
    // Source context: present only when the fact has a visible source, and
    // then `source_superseded_by` is always an array (empty unless the
    // source is superseded).
    if let Some(state) = fact.source_state { object.insert("source_state".to_owned(), json!(state)); }
    if let Some(millis) = fact.source_filed_at_millis {
        object.insert("source_filed_at".to_owned(), json!(epoch_millis_to_rfc3339(millis)));
    }
    if let Some(millis) = fact.source_event_time_millis {
        object.insert("source_event_time".to_owned(), json!(epoch_millis_to_rfc3339(millis)));
    }
    if let Some(successors) = fact.source_superseded_by {
        object.insert("source_superseded_by".to_owned(),
            json!(successors.iter().map(|id| id.hyphenated().to_string()).collect::<Vec<_>>()));
    }
    if let Some(quote) = fact.evidence_quote { object.insert("evidence_quote".to_owned(), json!(quote)); }
    if let Some(canonical)=fact.canonical_value { value["canonical_value"]=canonical_value_json(canonical); }
    value
}

fn knowledge_journal_entry_json(entry: crate::v2::knowledge_journal::V2JournalEntry) -> serde_json::Value {
    json!({
        "agent_name": entry.agent_name,
        "entry": entry.entry,
        "written_at": epoch_millis_to_rfc3339(entry.written_at_millis),
    })
}
