// codechi:test zit
use super::super::*;
use super::support::*;

const OK: &str = r#"{"result":{"content":[{"text":"ok"}]}}"#;

const HEADER: &str = "Found memories to ingest:
  a-proj: 1 file(s)
  b-proj: 1 file(s)

Note: existing project memories will be MOVED into the estate (source files
removed after confirmed writes). Estate machinery grades claims over time;
old secrets should be withdrawn or re-filed restricted after ingest.

";

fn declined() -> String {
    format!(
        "{HEADER}  Ingest 1 file(s) from 'a-proj'? [y/N/all]   Skipped 'a-proj'
  Ingest 1 file(s) from 'b-proj'? [y/N/all]   Skipped 'b-proj'

Ingest complete: filed 0, matched 0, discarded indexes 0, removed 0, skipped 0; declined 2
"
    )
}

#[test]
fn run_ingest_sweep_prints_swift_text() {
    let all = format!(
        "{HEADER}  Ingest 1 file(s) from 'a-proj'? [y/N/all]   a-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0
  b-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0

Ingest complete: filed 2, matched 0, discarded indexes 0, removed 2, skipped 0; declined 0
"
    );
    let rows: [(&str, bool, &str, String); 3] = [
        ("all", true, "all\n", all),
        ("n then EOF", true, "n\n", declined()),
        ("no projects dir", false, "", "No existing project memories found — nothing to ingest.\n".to_string()),
    ];
    for (name, with_fixture, input, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        if with_fixture {
            sweep_fixture(dir.path());
        }
        assert_eq!(run_sweep(dir.path(), vec![(200, OK), (200, OK)], input), expected, "{name}");
    }

    let dir = tempfile::tempdir().unwrap();
    sweep_fixture(dir.path());
    let printed = run_sweep(dir.path(), vec![(500, "internal error"), (200, OK)], "all\n");
    let fail = printed.find("[y/N/all]   fail x.md: Estate write failed: ").expect(&printed);
    let summary = printed
        .find("\n  a-proj: filed 0, matched 0, discarded indexes 0, removed 0, skipped 1\n")
        .expect(&printed);
    assert!(fail < summary, "{printed}");
    assert!(
        printed.ends_with("\nIngest complete: filed 1, matched 0, discarded indexes 0, removed 1, skipped 1; declined 0\n"),
        "{printed}"
    );
}

#[test]
fn run_ingest_sweep_ingest_all_drops_only_project_questions() {
    let all_without_prompt = format!(
        "{HEADER}  a-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0
  b-proj: filed 1, matched 0, discarded indexes 0, removed 1, skipped 0

Ingest complete: filed 2, matched 0, discarded indexes 0, removed 2, skipped 0; declined 0
"
    );
    let rows: [(&str, bool, &str, String); 2] = [
        ("asks per project", false, "n\nn\n", declined()),
        ("--ingest-all", true, "", all_without_prompt),
    ];
    for (name, ingest_all, input, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        sweep_fixture(dir.path());
        let daemon = MockDaemon::alive(vec![(200, OK), (200, OK)]);
        let mut out = Vec::new();
        run_ingest_sweep(&daemon, 4242, dir.path(), ingest_all, &mut input.as_bytes(), &mut out);
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
    }
}
