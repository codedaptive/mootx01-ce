use serving_lib::{ConformanceHarness, HarnessError};

use super::support::{case_folder, DirFolder, MethodPort};

const MATCHING: &str = r#"{"format":"serving-conformance-v1","cases":[
  {"name":"status","request":{"method":"ok"},"expect":{"status":200}},
  {"name":"body","request":{"method":"ok"},"expect":{"body":{"jsonrpc":"2.0","id":1,"result":{"value":7}}}},
  {"name":"bytes","request":{"method":"text"},"expect":{"bodyBytes":"plain text"}},
  {"name":"fields","request":{"method":"ok"},"expect":{"status":200,"fields":{"result.value":7,"id":1}}},
  {"name":"nothing expected","request":{"method":"teapot"},"expect":{}}
]}"#;

const DIFFERING: &str = r#"{"format":"serving-conformance-v1","cases":[
  {"name":"wrong status","request":{"method":"teapot"},"expect":{"status":200}},
  {"name":"wrong body","request":{"method":"ok"},"expect":{"body":{"result":7}}},
  {"name":"wrong bytes","request":{"method":"text"},"expect":{"bodyBytes":"plain text\n"}},
  {"name":"missing field","request":{"method":"ok"},"expect":{"fields":{"result.other":7}}},
  {"name":"wrong field","request":{"method":"ok"},"expect":{"fields":{"result.value":8}}},
  {"name":"reply not json","request":{"method":"text"},"expect":{"fields":{"a":1}}},
  {"name":"post fails","request":{"method":"gone"},"expect":{}}
]}"#;

#[test]
fn run_folder_reports_every_differing_case_in_file_order() {
    let folder = case_folder(
        "report",
        &[("b_differing.json", DIFFERING), ("a_matching.json", MATCHING)],
    );

    let port = MethodPort::default();

    let report = ConformanceHarness::run_folder(&port, &DirFolder(folder)).unwrap();

    assert_eq!(report.cases_run, 12);
    assert_eq!(port.posts(), 12);
    let differing: Vec<(&str, &str)> =
        report.differing.iter().map(|difference| (difference.file.as_str(), difference.case.as_str())).collect();
    let expected = ["wrong status", "wrong body", "wrong bytes", "missing field", "wrong field", "reply not json", "post fails"]
        .map(|case| ("b_differing.json", case));
    assert_eq!(differing, expected);
    for difference in &report.differing {
        assert!(!difference.detail.is_empty() && !difference.detail.contains('\n'), "{difference:?}");
    }
}

fn invalid(file: &str, reason: &str) -> HarnessError {
    HarnessError::InvalidCaseFile { file: file.to_string(), reason: reason.to_string() }
}

#[test]
fn run_folder_refuses_a_folder_not_wholly_in_the_format() {
    let rows = [
        (
            "other format",
            vec![("a_other.json", r#"{"format":"something-else","cases":[]}"#)],
            invalid("a_other.json", "format is not serving-conformance-v1"),
        ),
        ("not JSON", vec![("notes.txt", "plain text")], invalid("notes.txt", "not JSON")),
        ("malformed JSON", vec![("c_broken.json", "{not json")], invalid("c_broken.json", "not JSON")),
        (
            "unknown expect key",
            vec![(
                "d_keys.json",
                r#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{"method":"text"},"expect":{"status":200,"body_bytes":"x"}}]}"#,
            )],
            invalid("d_keys.json", "case a has unknown expect key body_bytes"),
        ),
        ("empty folder", Vec::new(), HarnessError::NoCases),
        (
            "zero cases",
            vec![("e_none.json", r#"{"format":"serving-conformance-v1","cases":[]}"#)],
            HarnessError::NoCases,
        ),
        (
            "mixed",
            vec![("a_matching.json", MATCHING), ("notes.txt", "plain text")],
            invalid("notes.txt", "not JSON"),
        ),
        ("no cases array", vec![("cases.json", r#"{"format":"serving-conformance-v1"}"#)], invalid("cases.json", "no cases array")),
        (
            "case without name",
            vec![("cases.json", r#"{"format":"serving-conformance-v1","cases":[{"request":{},"expect":{}}]}"#)],
            invalid("cases.json", "case 0 needs name, expect and one of request or requestBytes"),
        ),
        (
            "case without expect",
            vec![("cases.json", r#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{}}]}"#)],
            invalid("cases.json", "case 0 needs name, expect and one of request or requestBytes"),
        ),
        (
            "status not a number",
            vec![("cases.json", r#"{"format":"serving-conformance-v1","cases":[{"name":"a","request":{},"expect":{"status":"200"}}]}"#)],
            invalid("cases.json", "case a status is not an HTTP status"),
        ),
    ];
    for (index, (name, files, expected)) in rows.into_iter().enumerate() {
        let folder = case_folder(&format!("not-wholly-{index}"), &files);
        let port = MethodPort::default();
        let result = ConformanceHarness::run_folder(&port, &DirFolder(folder));
        assert!(result.is_err(), "{name}: expected folder refusal, got {result:?}");
        assert_eq!(result.unwrap_err(), expected, "{name}");
        assert_eq!(port.posts(), 0, "{name}");
    }
}
