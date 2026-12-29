// codechi:test rit

use std::{collections::BTreeMap, sync::Mutex};
use genius_locus_kit::EstateHandle;
use serving_lib::JsonValue;
use aria_mcp::v2::knowledge_journal::*;
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

fn uuid(s:&str)->Uuid{Uuid::parse_str(s).unwrap()}
fn args(items:impl IntoIterator<Item=(&'static str,JsonValue)>)->JsonValue{JsonValue::Object(items.into_iter().map(|(k,v)|(k.to_owned(),v)).collect::<BTreeMap<_,_>>())}
const ESTATE:&str="11111111-1111-4111-8111-111111111111"; const FACT:&str="22222222-2222-4222-8222-222222222222";
#[derive(Default)] struct Authority{calls:Mutex<Vec<V2KnowledgeJournalOperation>>}
impl V2KnowledgeJournalAuthority for Authority{fn admit(&self,op:V2KnowledgeJournalOperation)->Result<V2KnowledgeJournalAdmission,V2KnowledgeJournalError>{self.calls.lock().unwrap().push(op);Ok(V2KnowledgeJournalAdmission{estate_id:uuid(ESTATE),estate_handle:EstateHandle::new([1;16],0,0).unwrap(),caller_binding:"test".to_owned(),maximum_sensitivity:AdjectiveSensitivity::Elevated,exportable_only:false,now_millis:10,live_grant_id:None})}}
struct Lower; impl V2KnowledgeJournalLower for Lower{fn connection_proposals(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionProposalsRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Ok(vec![])}fn connection_search(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionSearchRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Ok(vec![])}fn connection_map(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionMapRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Ok(vec![])}fn file_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2FileFactRequest)->Result<V2KnowledgeFact,V2KnowledgeJournalError>{Ok(fact())}fn fact_search(&self,_:&V2KnowledgeJournalAdmission,_:&V2FactSearchRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>{Ok(vec![fact()])}fn retire_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2RetireFactRequest)->Result<(),V2KnowledgeJournalError>{Ok(())}fn review_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2ReviewFactRequest)->Result<(),V2KnowledgeJournalError>{Ok(())}fn fact_timeline(&self,_:&V2KnowledgeJournalAdmission,_:&V2FactTimelineRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>{Ok(vec![fact()])}fn write_journal(&self,_:&V2KnowledgeJournalAdmission,_:&V2WriteJournalRequest)->Result<V2JournalEntry,V2KnowledgeJournalError>{Ok(V2JournalEntry{agent_name:"mcp-agent".to_owned(),entry:"entry".to_owned(),written_at_millis:10})}fn read_journal(&self,_:&V2KnowledgeJournalAdmission,_:&V2ReadJournalRequest)->Result<Vec<V2JournalEntry>,V2KnowledgeJournalError>{Ok(vec![])}}
fn fact()->V2KnowledgeFact{V2KnowledgeFact{canonical_value:None,fact_id:uuid(FACT),subject:"s".to_owned(),predicate:"p".to_owned(),object:"o".to_owned(),source_memory_id:None,event_time_millis:10,state:"active".to_owned(),source_state:None,source_filed_at_millis:None,source_event_time_millis:None,source_superseded_by:None,evidence_quote:None,provisional:false}}
#[test] fn frozen_keys_and_dates_decode_strictly(){let r=V2FileFactRequest::decode(&args([("subject",JsonValue::String("s".to_owned())),("predicate",JsonValue::String("p".to_owned())),("object",JsonValue::String("o".to_owned())),("event_time",JsonValue::String("2026-09-08T12:30:45Z".to_owned()))])).unwrap();assert_eq!(r.event_time_millis,Some(1_788_870_645_000));
// Fact dates take no fractional seconds (plain ISO 8601).
let fractional=V2FileFactRequest::decode(&args([("subject",JsonValue::String("s".to_owned())),("predicate",JsonValue::String("p".to_owned())),("object",JsonValue::String("o".to_owned())),("event_time",JsonValue::String("2026-09-08T12:30:45.123Z".to_owned()))])).unwrap_err();assert_eq!(fractional.path,"$.event_time");let bad=V2ConnectionSearchRequest::decode(&args([("memory_id",JsonValue::String(FACT.to_owned())),("legacy",JsonValue::Bool(true))])).unwrap_err();assert_eq!(bad.path,"$.legacy");}
#[test] fn source_less_fact_is_structured_none_not_a_sentinel_uuid(){let a=Authority::default();let service=V2KnowledgeJournalService::new(a,Lower);let result=service.file_fact(V2FileFactRequest{subject:"s".to_owned(),predicate:"p".to_owned(),object:"o".to_owned(),source_memory_id:None,event_time_millis:None,estate_id:None}).unwrap();let V2KnowledgeJournalResult::Fact(filed)=&result else { panic!("expected fact result") };assert_eq!(filed.source_memory_id,None);assert_eq!(result,V2KnowledgeJournalResult::Fact(fact()));}
#[test] fn stable_operation_identities_reach_the_direct_service(){let a=Authority::default();let service=V2KnowledgeJournalService::new(a,Lower);let result=service.retire_fact(V2RetireFactRequest{fact_id:uuid(FACT),reason:None,estate_id:None}).unwrap();assert_eq!(result,V2KnowledgeJournalResult::Retired{fact_id:uuid(FACT)});assert_eq!(V2KnowledgeJournalOperation::RetireFact.tool_name(),RETIRE_FACT_TOOL);}

/// An authority refusal reaches the caller with its own code, before the lower runs.
struct RefusingAuthority;
impl V2KnowledgeJournalAuthority for RefusingAuthority{fn admit(&self,_:V2KnowledgeJournalOperation)->Result<V2KnowledgeJournalAdmission,V2KnowledgeJournalError>{Err(V2KnowledgeJournalError::Refused{code:"knowledge_not_authorized".to_owned(),message:"Knowledge access is not authorized for this caller.".to_owned(),retryable:false})}}

/// A lower that fails every operation with one chosen error, to show which
/// failures the service passes through and which it reports as a generic
/// operation failure.
struct FailingLower(V2KnowledgeJournalError);
impl V2KnowledgeJournalLower for FailingLower{
    fn connection_proposals(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionProposalsRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn connection_search(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionSearchRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn connection_map(&self,_:&V2KnowledgeJournalAdmission,_:&V2ConnectionMapRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn file_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2FileFactRequest)->Result<V2KnowledgeFact,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn fact_search(&self,_:&V2KnowledgeJournalAdmission,_:&V2FactSearchRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn retire_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2RetireFactRequest)->Result<(),V2KnowledgeJournalError>{Err(self.0.clone())}
    fn review_fact(&self,_:&V2KnowledgeJournalAdmission,_:&V2ReviewFactRequest)->Result<(),V2KnowledgeJournalError>{Err(self.0.clone())}
    fn fact_timeline(&self,_:&V2KnowledgeJournalAdmission,_:&V2FactTimelineRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn write_journal(&self,_:&V2KnowledgeJournalAdmission,_:&V2WriteJournalRequest)->Result<V2JournalEntry,V2KnowledgeJournalError>{Err(self.0.clone())}
    fn read_journal(&self,_:&V2KnowledgeJournalAdmission,_:&V2ReadJournalRequest)->Result<Vec<V2JournalEntry>,V2KnowledgeJournalError>{Err(self.0.clone())}
}

#[test]
fn connection_proposals_decode_defaults_and_optional_estate() {
    let default = V2ConnectionProposalsRequest::decode(&args([])).unwrap();
    assert_eq!(default.limit, 50);
    assert_eq!(default.estate_id, None);
    let explicit = V2ConnectionProposalsRequest::decode(&args([
        ("limit", JsonValue::try_from(serde_json::json!(500)).unwrap()),
        ("estate_id", JsonValue::String(ESTATE.to_owned())),
    ])).unwrap();
    assert_eq!(explicit.limit, 500);
    assert_eq!(explicit.estate_id, Some(uuid(ESTATE)));
    assert_eq!(V2ConnectionProposalsRequest::decode(&args([("estate_id", JsonValue::String("not-a-uuid".to_owned()))])).unwrap_err().path, "$.estate_id");
}

#[test]
fn connection_proposals_decode_rejects_unknown_keys_and_zero_and_clamps_large_limits() {
    assert_eq!(V2ConnectionProposalsRequest::decode(&args([("legacy", JsonValue::Bool(true))])).unwrap_err().path, "$.legacy");
    let zero = V2ConnectionProposalsRequest::decode(&args([("limit", JsonValue::try_from(serde_json::json!(0)).unwrap())] )).unwrap_err();
    assert_eq!(zero.path, "$.limit");
    assert_eq!(zero.message, "Argument 'limit' must be at least 1.");
    // Above the maximum is clamped, as the connection reads' limit is.
    let over = V2ConnectionProposalsRequest::decode(&args([("limit", JsonValue::try_from(serde_json::json!(501)).unwrap())] )).unwrap();
    assert_eq!(over.limit, 500);
}

fn search()->V2FactSearchRequest{V2FactSearchRequest::decode(&args([])).unwrap()}
fn file()->V2FileFactRequest{V2FileFactRequest{subject:"s".to_owned(),predicate:"p".to_owned(),object:"o".to_owned(),source_memory_id:Some(uuid(FACT)),event_time_millis:None,estate_id:None}}

#[test] fn an_authority_refusal_keeps_its_code_and_the_lower_never_runs(){
    let service=V2KnowledgeJournalService::new(RefusingAuthority,FailingLower(V2KnowledgeJournalError::Failed("lower must not run".to_owned())));
    let refused=service.fact_search(search()).unwrap_err();
    assert_eq!(refused,V2KnowledgeJournalError::Refused{code:"knowledge_not_authorized".to_owned(),message:"Knowledge access is not authorized for this caller.".to_owned(),retryable:false});
    assert_eq!(service.retire_fact(V2RetireFactRequest{fact_id:uuid(FACT),reason:None,estate_id:None}).unwrap_err(),refused);
}

#[test] fn the_fact_reads_refuse_a_foreign_estate_before_the_lower(){
    let service=V2KnowledgeJournalService::new(Authority::default(),FailingLower(V2KnowledgeJournalError::Failed("lower must not run".to_owned())));
    let foreign=Some(uuid(FACT));
    let mut request=search();request.estate_id=foreign;
    assert_eq!(service.fact_search(request).unwrap_err(),V2KnowledgeJournalError::estate_unavailable());
    let timeline=V2FactTimelineRequest{canonical_query:None,subject:"s".to_owned(),predicate:None,limit:5,estate_id:foreign};
    assert_eq!(service.fact_timeline(timeline).unwrap_err(),V2KnowledgeJournalError::estate_unavailable());
    assert_eq!(V2KnowledgeJournalError::estate_unavailable(),V2KnowledgeJournalError::InvalidArgument{code:"invalid_argument".to_owned(),path:"estate_id".to_owned(),message:"The requested estate is unavailable.".to_owned()});
}

/// A lower refusal keeps its own code on `fileFact` only (`source_unavailable`);
/// on the other operations the same refusal is reported as `operation_failed`.
#[test] fn source_unavailable_reaches_the_caller_on_file_fact_only(){
    let service=V2KnowledgeJournalService::new(Authority::default(),FailingLower(V2KnowledgeJournalError::source_unavailable()));
    assert_eq!(service.file_fact(file()).unwrap_err(),V2KnowledgeJournalError::Refused{code:"source_unavailable".to_owned(),message:"The supplied source memory is not available to this caller.".to_owned(),retryable:false});
    assert_eq!(service.fact_search(search()).unwrap_err(),V2KnowledgeJournalError::Failed("The supplied source memory is not available to this caller.".to_owned()));
}

/// A provider without a canonical query throws `canonical_fact_query_unavailable`,
/// which the dispatcher reports as `operation_failed` because only `fileFact`
/// catches backend refusals.
#[test] fn a_missing_canonical_provider_is_an_operation_failure(){
    let service=V2KnowledgeJournalService::new(Authority::default(),Lower);
    let request=V2FactSearchRequest::decode(&args([("source_states",JsonValue::Array(vec![JsonValue::String("current".to_owned())]))])).unwrap();
    assert!(request.canonical_query.is_some());
    assert_eq!(service.fact_search(request).unwrap_err(),V2KnowledgeJournalError::Failed("Canonical fact enumeration is unavailable for this provider.".to_owned()));
}

/// Invalid-argument failures (`fact_unavailable` on retire) and other lower
/// failures pass through the service unchanged.
#[test] fn fact_unavailable_and_lower_failures_pass_through(){
    let hidden=V2KnowledgeJournalService::new(Authority::default(),FailingLower(V2KnowledgeJournalError::fact_unavailable()));
    assert_eq!(hidden.retire_fact(V2RetireFactRequest{fact_id:uuid(FACT),reason:None,estate_id:None}).unwrap_err(),
        V2KnowledgeJournalError::InvalidArgument{code:"fact_unavailable".to_owned(),path:"fact_id".to_owned(),message:"The target fact is not available to this caller.".to_owned()});
    let broken=V2KnowledgeJournalService::new(Authority::default(),FailingLower(V2KnowledgeJournalError::Failed("store".to_owned())));
    assert_eq!(broken.read_journal(V2ReadJournalRequest{limit:1,before_millis:None,after_millis:None,estate_id:None}).unwrap_err(),V2KnowledgeJournalError::Failed("store".to_owned()));
}
