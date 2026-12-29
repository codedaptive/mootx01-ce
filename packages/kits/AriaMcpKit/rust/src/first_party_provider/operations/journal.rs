//! The knowledge-journal operations: facts, proposals and the journal.

use serde_json::{Map, Value};

use crate::surface::KnowledgeJournalRequest;
use crate::v2::knowledge_journal::{V2FactSearchRequest, V2KnowledgeJournalError};

use super::super::call::Call;
use super::{decode, CEILING};

pub(super) fn run(call: &Call<'_>, arguments: Map<String, Value>) -> Result<Value, String> {
    use crate::v2::knowledge_journal::{
        V2ConnectionProposalsRequest, V2FileFactRequest, V2ReadJournalRequest, V2RetireFactRequest,
        V2ReviewFactRequest,
    };
    let request = match call.name {
        "moot_file_fact" => KnowledgeJournalRequest::FileFact(decode(&arguments, V2FileFactRequest::decode)?),
        "moot_fact_search" => KnowledgeJournalRequest::FactSearch(fact_search_request(arguments.clone())?),
        "moot_retire_fact" => KnowledgeJournalRequest::RetireFact(decode(&arguments, V2RetireFactRequest::decode)?),
        "moot_review_fact" => KnowledgeJournalRequest::ReviewFact(decode(&arguments, V2ReviewFactRequest::decode)?),
        "moot_connection_proposals" =>
            KnowledgeJournalRequest::ConnectionProposals(decode(&arguments, V2ConnectionProposalsRequest::decode)?),
        _ => KnowledgeJournalRequest::ReadJournal(decode(&arguments, V2ReadJournalRequest::decode)?),
    };
    let (tool, effect, outcome) = crate::surface::knowledge_journal_outcome(
        request,
        call.host.registry,
        *crate::first_party_provider::contract_identity::PROVIDER_NAME,
        CEILING,
        None,
        call.now_millis,
    );
    match outcome {
        // Swift's journal throws these, and the executor answers a thrown
        // failure as `operation_failed`; a refusal keeps its own code.
        Err(V2KnowledgeJournalError::InvalidArgument { message, .. } | V2KnowledgeJournalError::Failed(message)) =>
            Err(message),
        // A write replies through the same confirmation builder as the
        // public lane, fed the call's arguments.
        outcome => crate::surface::render_knowledge_journal(tool, effect, outcome, &Value::Object(arguments), &call.meta)
            .map_err(|error| error.message),
    }
}

/// The exact selectors are provider grammar: removed before the public
/// decoder, so the public v2 grammar stays as published, and set on the typed
/// request. An empty `subject_exact` applies no subject selector; an empty
/// `source_id_exact` selects sourceless facts.
fn fact_search_request(mut arguments: Map<String, Value>) -> Result<V2FactSearchRequest, String> {
    let mut take = |key: &str| arguments.remove(key).and_then(|value| value.as_str().map(str::to_owned));
    let source_id_exact = take("source_id_exact");
    let subject_exact = take("subject_exact").filter(|subject| !subject.is_empty());
    let mut request = decode(&arguments, V2FactSearchRequest::decode)?;
    request.source_id_exact = source_id_exact;
    request.subject_exact = subject_exact;
    Ok(request)
}
