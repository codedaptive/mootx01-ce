// codechi:test zit
use serving_lib::HarnessError;

use super::support::{report_rows, run};

#[test]
fn run_folder_applies_the_case_rules() {
    let accepted = |status: &'static str| {
        move || {
            let case = format!(r#"{{"name":"a","request":{{"method":"x"}},"expect":{{"status":{status}}}}}"#);
            let (result, _) = run(200, &case);
            assert_eq!(result.unwrap().differing, Vec::new());
            let (result, _) = run(201, &case);
            assert_eq!(result.unwrap().differing.len(), 1);
        }
    };
    let refused = |case: String, reason: &'static str| {
        move || {
            let (result, frames) = run(200, &case);
            assert_eq!(
                result,
                Err(HarnessError::InvalidCaseFile { file: "cases.json".to_string(), reason: reason.to_string() })
            );
            assert!(frames.is_empty());
        }
    };
    let status_refused = |status: &'static str| {
        refused(
            format!(r#"{{"name":"a","request":{{}},"expect":{{"status":{status}}}}}"#),
            "case a status is not an HTTP status",
        )
    };
    let raw = r#"{"jsonrpc": "2.0", "id": 9, "method": "#;
    let request_bytes = move || {
        let case = format!(
            r#"{{"name":"raw","requestBytes":{},"expect":{{"status":200,"fields":{{"error.code":-32700}}}}}}"#,
            serde_json::to_string(raw).unwrap()
        );
        let (result, frames) = run(200, &case);
        assert_eq!(result.unwrap().differing, Vec::new());
        assert_eq!(frames, vec![raw.as_bytes().to_vec()]);
    };
    let neither = "case 0 needs name, expect and one of request or requestBytes";
    report_rows(&[
        ("status 200.0", &accepted("200.0")),
        ("status 2e2", &accepted("2e2")),
        ("status -1", &status_refused("-1")),
        ("status 99", &status_refused("99")),
        ("status 600", &status_refused("600")),
        ("status 200.5", &status_refused("200.5")),
        (
            "both request and requestBytes",
            &refused(
                r#"{"name":"a","request":{},"requestBytes":"{}","expect":{}}"#.to_string(),
                "case a has both request and requestBytes",
            ),
        ),
        ("neither request nor requestBytes", &refused(r#"{"name":"a","expect":{}}"#.to_string(), neither)),
        (
            "bodyBytes not a string",
            &refused(
                r#"{"name":"a","request":{},"expect":{"bodyBytes":7}}"#.to_string(),
                "case a bodyBytes is not a string",
            ),
        ),
        (
            "fields not an object",
            &refused(r#"{"name":"a","request":{},"expect":{"fields":[1]}}"#.to_string(), "case a fields is not an object"),
        ),
        (
            "requestBytes not a string",
            &refused(r#"{"name":"a","requestBytes":7,"expect":{}}"#.to_string(), "case a requestBytes is not a string"),
        ),
        ("requestBytes posted byte for byte", &request_bytes),
    ]);
}
