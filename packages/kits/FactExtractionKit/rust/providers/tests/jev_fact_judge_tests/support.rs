use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::jev_fact_judge::*;

/// A canned stand-in for a TypeSafe key.
pub(super) const CANNED_KEY: &str = "fixture-jev-key-NOT-REAL-7f3a9c";
pub(super) const PERMITTED: FactSourceAccess = FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 0, vault_class: false };

/// The shared request fixture (Swift: `JevFactJudgeTests.requestFixture`).
pub(super) const REQUEST_FIXTURE: &str = r#"{"model":"jev-latest","questions":{"stated":{"criteria":{"false":"the text does not support the fact, a value is wrong or invented, or it does not fit the template meaning","true":"the text states or clearly implies the fact, and the fact fits the template meaning"},"instructions":"Is the fact true according to the text: does the text state or clearly imply it, with every value in the fact supported by the text, and does it match the meaning of its template?","type":"noul"}},"state":{"fact":"routine: action = plays chess; actor = Maya","template meaning":"routine: a habitual or recurring activity of a person","text":"Maya plays chess every \"Sunday\".\nShe/he wins."}}"#;

/// Records every request and answers from a script.
pub(super) struct StubTransport {
    replies: Mutex<Vec<Result<JevHttpResponse, JevJudgeFailure>>>,
    pub(super) requests: Mutex<Vec<(Vec<u8>, String)>>,
}

impl StubTransport {
    pub(super) fn new(replies: Vec<Result<JevHttpResponse, JevJudgeFailure>>) -> Arc<Self> {
        Arc::new(Self { replies: Mutex::new(replies), requests: Mutex::new(Vec::new()) })
    }
    pub(super) fn count(&self) -> usize { self.requests.lock().unwrap().len() }
}

impl JevTransport for StubTransport {
    fn post(&self, body: &[u8], bearer: &str) -> Result<JevHttpResponse, JevJudgeFailure> {
        self.requests.lock().unwrap().push((body.to_vec(), bearer.to_string()));
        let mut replies = self.replies.lock().unwrap();
        if replies.is_empty() { Err(JevJudgeFailure::Offline) } else { replies.remove(0) }
    }
}

/// Always 0.42, on the device.
pub(super) struct FixedLocal;
impl FactJudge for FixedLocal {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: 0.42 })
    }
}

pub(super) fn answer(noul: &str) -> Result<JevHttpResponse, JevJudgeFailure> {
    Ok(JevHttpResponse { status: 200, body: format!(r#"{{"answers":{{"stated":{{"noul":{noul}}}}}}}"#).into_bytes() })
}

pub(super) fn status(code: u16, body: &[u8]) -> Result<JevHttpResponse, JevJudgeFailure> {
    Ok(JevHttpResponse { status: code, body: body.to_vec() })
}

pub(super) fn candidate() -> FactJudgeCandidate {
    FactJudgeCandidate {
        template: "routine".into(),
        variant: None,
        fields: BTreeMap::from([("action".into(), "plays chess".into()), ("actor".into(), "Maya".into()), ("when".into(), String::new())]),
    }
}

pub(super) fn judge_over(local: Option<Arc<dyn FactJudge>>, transport: Arc<StubTransport>, log: Option<JevFailureLog>) -> JevFactJudge {
    JevFactJudge::new(local, jev_fixed_key(JevKey::new(CANNED_KEY).unwrap()), transport, log, Arc::new(|| 0))
}
