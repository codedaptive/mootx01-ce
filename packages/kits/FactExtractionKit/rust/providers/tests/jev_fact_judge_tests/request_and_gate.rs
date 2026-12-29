// codechi:test rit
use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::{FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::jev_fact_judge::*;

use super::support::*;

#[test]
fn the_body_is_the_labs_request_byte_for_byte_and_the_request_is_http_1_0() {
    assert_eq!(jev_claim(&candidate()), "routine: action = plays chess; actor = Maya");
    let body = jev_body(&candidate(), "Maya plays chess every \"Sunday\".\nShe/he wins.", jev_template_meaning("routine").unwrap());
    assert_eq!(String::from_utf8(body.clone()).unwrap(), REQUEST_FIXTURE);
    assert_eq!(JEV_TEMPLATE_MEANINGS.len(), 38);
    assert_eq!(jev_template_meaning("birthday"), None);
    let request = String::from_utf8(jev_request_bytes(&body, CANNED_KEY)).unwrap();
    assert_eq!(request, format!(
        "POST /v1/systemone HTTP/1.0\r\nHost: api.typesafe.ai\r\nAuthorization: Bearer {CANNED_KEY}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{REQUEST_FIXTURE}",
        body.len()));
}

#[test]
fn a_source_that_may_not_leave_the_device_sends_nothing_and_gets_the_local_verdict() {
    let refused = [
        FactSourceAccess { sensitivity: 0, exportability: 0, provenance_sensitivity: 0, vault_class: false },   // not exportable (the default)
        FactSourceAccess { sensitivity: 32, exportability: 32, provenance_sensitivity: 0, vault_class: false }, // private tier
        FactSourceAccess { sensitivity: 48, exportability: 32, provenance_sensitivity: 0, vault_class: false }, // secret
        FactSourceAccess { sensitivity: 8, exportability: 32, provenance_sensitivity: 0, vault_class: false },  // between tiers: unknown
        FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 0, vault_class: true },   // vault-class (operational bit 30)
        FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 48, vault_class: false }, // captured secret, relabelled
        FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 32, vault_class: false }, // captured restricted
        FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 8, vault_class: false },  // capture value between tiers
        FactSourceAccess::LOCAL_ONLY,
    ];
    for source in refused {
        let stub = StubTransport::new(vec![answer("0.99")]);
        let judge = judge_over(Some(Arc::new(FixedLocal)), stub.clone(), None);
        assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &source).unwrap(), FactJudgment::Local { confidence: 0.42 });
        assert_eq!(stub.count(), 0, "{source:?}");
    }
    assert!(FactSourceAccess { sensitivity: 16, exportability: 32, provenance_sensitivity: 0, vault_class: false }.permits_leaving_device());
    let stub = StubTransport::new(vec![answer("0.93")]);
    let judge = judge_over(Some(Arc::new(FixedLocal)), stub.clone(), None);
    assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &PERMITTED).unwrap(), FactJudgment::Jev { p_true: 0.93, cut: 0.89 });
    let requests = stub.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].1, CANNED_KEY);
    // A template without a meaning is not sent.
    let birthday = FactJudgeCandidate {
        template: "birthday".into(), variant: None,
        fields: BTreeMap::from([("subject".into(), "Maya".into()), ("value".into(), "1 May".into())]),
    };
    let quiet = StubTransport::new(vec![]);
    assert_eq!(judge_over(Some(Arc::new(FixedLocal)), quiet.clone(), None)
        .judge(&birthday, "Maya was born on 1 May.", &PERMITTED).unwrap(), FactJudgment::Local { confidence: 0.42 });
    assert_eq!(quiet.count(), 0);
}
