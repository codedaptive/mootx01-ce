use fact_extraction_kit::*;
use std::sync::Mutex;
use support::*;

mod support;

#[test]
fn fixture_rows() {
    use AdapterAssignmentCause::{NoEvidence, NoPositives, Tie};
    use TemplateAdapterPick::{Assigned, Measured};
    let table = fixture_table();
    assert_eq!(table.rows().len(), 40);
    for expected in [
        row("decision", "E-v59", Measured),
        row("tool_behavior", "E-v66", Measured),
        row("identifier", "E-v61", Measured),
        row("configuration", "E-v62", Measured),
        row("assistant_info", "E-v72", Measured),
        row("correction", "E-v71", Measured),
        row("age", "E-v65", Assigned(NoEvidence)),
        row("contact", "E-v65", Assigned(NoPositives)),
        row("issue", "E-v59", Assigned(Tie)),
        row("relationship", "E-v65", Assigned(Tie)),
    ] {
        assert_eq!(table.row(&expected.template), Some(&expected));
    }
    for template in [
        "attribute", "characteristic", "commitment", "confirmation", "event", "pattern",
        "possession", "preference", "routine", "schedule", "terms", "work_event",
    ] {
        assert_eq!(table.row(template), Some(&base_row(template)), "{template}");
    }
    assert_eq!(table.row("absent"), None);
}

#[test]
fn chooser_cases() {
    let table = fixture_table();
    let fixture = fixture();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    assert!(cases.iter().any(|case| case["serve_base"] == true));
    assert!(cases.iter().any(|case| case["reason"].as_str().is_some_and(|r| r.starts_with("adapter ") && r.ends_with(" not installed"))));
    assert!(cases.iter().any(|case| case["reason"].as_str().is_some_and(|r| r.starts_with("no adapter for "))));
    for case in cases {
        let template = case["template"].as_str().unwrap();
        let load = match case["load"].as_str().unwrap() {
            "loaded" => TemplateAdapterLoad::Loaded,
            "not_installed" => TemplateAdapterLoad::NotInstalled,
            "refused" => TemplateAdapterLoad::Refused(case["refusal"].as_str().unwrap().into()),
            other => panic!("{template}: unknown load {other}"),
        };
        let loader = StandInLoader { load, asked: Mutex::new(vec![]) };
        let serve_base = case["serve_base"] == true;
        let expected = if serve_base {
            TemplateAdapterChoice::ServeBase
        } else if let Some(adapter) = case["adapter"].as_str() {
            TemplateAdapterChoice::Serve(adapter.into())
        } else {
            TemplateAdapterChoice::Unavailable(case["reason"].as_str().unwrap().into())
        };
        assert_eq!(choose_template_adapter(template, &table, &loader), expected, "{template}");
        let no_row = case["reason"].as_str().is_some_and(|r| r.starts_with("no adapter for"));
        let asked = if serve_base || no_row { vec![] } else { vec![table.row(template).unwrap().adapter_id.clone().unwrap()] };
        assert_eq!(*loader.asked.lock().unwrap(), asked, "{template}");
    }
}

#[test]
fn row_shape_refused() {
    for (row, json, message) in [
        (
            TemplateAdapterRow { template: "age".into(), adapter_id: Some("E-v65".into()), pick: TemplateAdapterPick::Base },
            r#"{"rows":[{"template":"age","adapter":"E-v65","picked":"base"}]}"#,
            "template adapter table row age picks base but names adapter E-v65",
        ),
        (
            TemplateAdapterRow { template: "age".into(), adapter_id: None, pick: TemplateAdapterPick::Measured },
            r#"{"rows":[{"template":"age","picked":"measured"}]}"#,
            "template adapter table row age names no adapter",
        ),
    ] {
        assert_eq!(TemplateAdapterTable::new(vec![row]), Err(FactExtractionError::InvalidRequest(message.into())));
        match TemplateAdapterTable::from_json(json.as_bytes()) {
            Err(FactExtractionError::InvalidRequest(actual)) => assert!(actual.contains(message), "{actual}"),
            other => panic!("expected InvalidRequest containing {message}, got {other:?}"),
        }
    }
    let table = TemplateAdapterTable::from_json(br#"{"rows":[{"template":"age","picked":"base"}]}"#).unwrap();
    assert_eq!(table.row("age"), Some(&base_row("age")));
}

#[test]
fn duplicate_template_refused() {
    let rows = vec![
        row("age", "E-v65", TemplateAdapterPick::Measured),
        row("age", "E-v59", TemplateAdapterPick::Measured),
    ];
    assert_eq!(
        TemplateAdapterTable::new(rows),
        Err(FactExtractionError::InvalidRequest("template adapter table names age twice".into()))
    );
}
