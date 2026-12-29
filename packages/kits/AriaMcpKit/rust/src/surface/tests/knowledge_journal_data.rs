// codechi:test rit
//! Unit tests for `knowledge_journal_data`'s rendering of ordinary v2 fact results.

use crate::surface::*;

#[test]
fn ordinary_v2_fact_results_preserve_template_payload_and_omit_absent_payloads() {
    use crate::v2::knowledge_journal::{V2KnowledgeFact,V2KnowledgeJournalResult};
    let canonical=locus_kit::fact_query::KGFactCanonicalValue {
        catalog_id:"catalog".into(),catalog_digest:"digest".into(),shape_id:"work".into(),predicate_id:"works_at".into(),
        value_type:"text".into(),normalized_value:"Acme".into(),temporal_precision:None,assertion_kind:locus_kit::kg_fact_operational::KGAssertionKind::Asserted,
        polarity:"positive".into(),modality:"factual".into(),attribution:None,payload_version:3,source_attribution_proof:None,
        template_payload:Some(locus_kit::fact_query::KGFactTemplatePayload {
            template:"occupation".into(),variant:None,parent:"Routine Activities".into(),
            fields:[("subject".into(),"Jane".into()),("employer".into(),"Acme".into()),("role".into(),"engineer".into())].into(),
            conversation_date:Some("2026-09-26".into()),speaker:Some("user".into()),source_row_id:"source#0".into(),library_digest:"library".into(),bit:None,
            confidence:None,finder_confidence:None }),
    };
    let fact=V2KnowledgeFact {fact_id:uuid::Uuid::nil(),subject:"Jane".into(),predicate:"works_at".into(),object:"Acme".into(),source_memory_id:None,event_time_millis:0,state:"active".into(),source_state:None,source_filed_at_millis:None,source_event_time_millis:None,source_superseded_by:None,evidence_quote:None,canonical_value:Some(canonical),provisional:false};
    let result=knowledge_journal_data(V2KnowledgeJournalResult::Facts(vec![fact.clone()]));
    assert_eq!(result["facts"][0]["canonical_value"]["templatePayload"]["fields"]["role"],"engineer");
    assert_eq!(result["facts"][0]["canonical_value"]["templatePayload"]["conversationDate"],"2026-09-26");
    let mut legacy=fact;legacy.canonical_value=None;
    let result=knowledge_journal_data(V2KnowledgeJournalResult::Facts(vec![legacy]));
    assert!(result["facts"][0].get("canonical_value").is_none());
}
