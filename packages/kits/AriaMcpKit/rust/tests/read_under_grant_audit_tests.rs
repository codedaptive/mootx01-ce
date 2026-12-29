// codechi:test rit
use std::collections::BTreeSet;

use aria_mcp::v2::read_under_grant_audit::{
    admit, admit_with_rerun, diagnostic_line, ReadUnderGrantCandidate, MAXIMUM_RERUNS,
};
use locus_kit::adjectives::AdjectiveSensitivity::{self, Elevated, Normal, Restricted, Secret};
use uuid::Uuid;

const ESTATE: &str = "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA";
const GRANT: &str = "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB";
const FIRST: &str = "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC";
const SECOND: &str = "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD";
const THIRD: &str = "EEEEEEEE-EEEE-4EEE-8EEE-EEEEEEEEEEEE";

fn estate() -> Uuid { Uuid::parse_str(ESTATE).unwrap() }
fn grant() -> Option<Uuid> { Some(Uuid::parse_str(GRANT).unwrap()) }
fn candidate(id: &str, sensitivity: AdjectiveSensitivity) -> ReadUnderGrantCandidate {
    ReadUnderGrantCandidate { id: id.to_owned(), sensitivity }
}
fn ids(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn admit_drops_a_drawer_whose_audit_failed_and_keeps_one_that_passed() {
    let normal = candidate("normal", Normal);
    let failed = candidate(FIRST, Restricted);
    let passed = candidate(SECOND, Secret);
    let mut audited = Vec::new();
    let result = admit(&[normal.clone(), failed, passed.clone()], estate(), grant(), |item| {
        audited.push(item.id.clone());
        if item.id == FIRST { Err("write failed") } else { Ok(()) }
    });
    assert_eq!(audited, vec![FIRST, SECOND]);
    assert_eq!(result.admitted, vec![normal, passed]);
    assert_eq!(result.failed_ids, ids(&[FIRST]));
    assert_eq!(result.lines.len(), 1);
}

#[test]
fn admit_never_audits_normal_or_elevated_drawers() {
    let normal = candidate("normal", Normal);
    let elevated = candidate("elevated", Elevated);
    let mut audit_calls = 0;
    let result = admit(&[normal.clone(), elevated.clone()], estate(), grant(), |_| -> Result<(), ()> {
        audit_calls += 1;
        Err(())
    });
    assert_eq!(audit_calls, 0);
    assert_eq!(result.admitted, vec![normal, elevated]);
    assert!(result.failed_ids.is_empty());
    assert!(result.lines.is_empty());
}

#[test]
fn admit_writes_one_exact_line_per_failed_audit() {
    let result = admit(
        &[candidate(FIRST, Restricted), candidate(SECOND, Secret), candidate(FIRST, Restricted)],
        estate(), grant(), |_| -> Result<(), ()> { Err(()) },
    );
    assert!(result.admitted.is_empty());
    assert_eq!(result.failed_ids, ids(&[FIRST, SECOND]));
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=dddddddd-dddd-4ddd-8ddd-dddddddddddd grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
    ]);
}

#[test]
fn diagnostic_line_says_none_without_a_grant_id() {
    assert_eq!(
        diagnostic_line(estate(), FIRST, None),
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=none",
    );
}

#[test]
fn admit_with_rerun_does_not_rerun_when_every_audit_passes() {
    let initial = vec![candidate("normal", Normal), candidate(FIRST, Restricted)];
    let mut reruns = 0;
    let result = admit_with_rerun(initial.clone(), estate(), grant(), |_| -> Result<(), ()> { Ok(()) }, |_| {
        reruns += 1;
        Ok::<_, ()>(vec![])
    });
    assert_eq!(reruns, 0);
    assert_eq!(result.admitted, initial);
    assert!(result.failed_ids.is_empty());
    assert!(result.lines.is_empty());
}

#[test]
fn admit_with_rerun_excludes_the_failed_ids_and_audits_new_restricted_hits() {
    let initial = vec![candidate(FIRST, Restricted), candidate("normal", Normal)];
    let replacement = candidate(SECOND, Secret);
    let mut audited = Vec::new();
    let mut excluded = Vec::new();
    let result = admit_with_rerun(initial, estate(), grant(), |item| {
        audited.push(item.id.clone());
        if item.id == FIRST { Err(()) } else { Ok(()) }
    }, |failed| {
        excluded.push(failed.clone());
        Ok::<_, ()>(vec![candidate("normal", Normal), candidate(FIRST, Restricted), replacement.clone()])
    });
    assert_eq!(excluded, vec![ids(&[FIRST])]);
    assert_eq!(audited, vec![FIRST, SECOND]);
    assert_eq!(result.admitted, vec![candidate("normal", Normal), replacement]);
    assert_eq!(result.failed_ids, ids(&[FIRST]));
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
    ]);
}

#[test]
fn admit_with_rerun_never_audits_an_id_twice() {
    let mut audited = Vec::new();
    let mut excluded = Vec::new();
    let mut rounds = 0;
    let result = admit_with_rerun(
        vec![candidate("pass", Restricted), candidate("fail1", Restricted), candidate("pass", Restricted)],
        estate(), grant(),
        |item| {
            audited.push(item.id.clone());
            if item.id.starts_with("fail") { Err(()) } else { Ok(()) }
        },
        |failed| {
            excluded.push(failed.clone());
            rounds += 1;
            if rounds == 1 {
                Ok::<_, ()>(vec![candidate("pass", Restricted), candidate("fail1", Restricted), candidate("fail2", Secret)])
            } else {
                Ok(vec![candidate("pass", Restricted), candidate("fail1", Restricted), candidate("fail2", Secret)])
            }
        },
    );
    assert_eq!(audited, vec!["pass", "fail1", "fail2"]);
    assert_eq!(excluded, vec![ids(&["fail1"]), ids(&["fail1", "fail2"])]);
    assert_eq!(result.admitted, vec![candidate("pass", Restricted)]);
    assert_eq!(result.failed_ids, ids(&["fail1", "fail2"]));
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=fail1 grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=fail2 grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
    ]);
}

#[test]
fn admit_with_rerun_stops_at_the_bound_and_drops_unaudited_restricted_hits() {
    let mut rounds = 0;
    let mut excluded = Vec::new();
    let result = admit_with_rerun(
        vec![candidate("fail0", Restricted)], estate(), grant(),
        |_| -> Result<(), ()> { Err(()) },
        |failed| {
            excluded.push(failed.clone());
            rounds += 1;
            Ok::<_, ()>(vec![candidate("normal", Normal), candidate(&format!("fail{rounds}"), Restricted)])
        },
    );
    assert_eq!(MAXIMUM_RERUNS, 3);
    assert_eq!(rounds, 3);
    assert_eq!(excluded, vec![ids(&["fail0"]), ids(&["fail0", "fail1"]), ids(&["fail0", "fail1", "fail2"])]);
    assert_eq!(result.admitted, vec![candidate("normal", Normal)]);
    assert_eq!(result.failed_ids, ids(&["fail0", "fail1", "fail2", "fail3"]));
    assert_eq!(result.lines.len(), 4);
}

#[test]
fn admit_with_rerun_serves_the_first_result_when_the_first_rerun_fails() {
    let mut reruns = 0;
    let result = admit_with_rerun(
        vec![candidate("normal", Normal), candidate(FIRST, Restricted)], estate(), grant(),
        |_| -> Result<(), ()> { Err(()) },
        |_| -> Result<Vec<ReadUnderGrantCandidate>, &str> {
            reruns += 1;
            Err("rerun failed")
        },
    );
    assert_eq!(result.admitted, vec![candidate("normal", Normal)]);
    assert_eq!(result.failed_ids, ids(&[FIRST]));
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
        "[aria-mcp] sensitivity read-under-grant rerun failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
    ]);
    assert_eq!(reruns, 1);
}

#[test]
fn admit_with_rerun_serves_the_gated_result_when_a_rerun_fails() {
    let mut reruns = 0;
    let result = admit_with_rerun(
        vec![candidate("normal", Normal), candidate(FIRST, Restricted)], estate(), grant(),
        |item| -> Result<(), ()> {
            if item.id == FIRST || item.id == THIRD { Err(()) } else { Ok(()) }
        },
        |_| {
            reruns += 1;
            if reruns == 1 {
                Ok(vec![candidate("normal", Normal), candidate(SECOND, Secret), candidate(THIRD, Restricted)])
            } else {
                Err("rerun failed")
            }
        },
    );
    assert_eq!(result.admitted, vec![candidate("normal", Normal), candidate(SECOND, Secret)]);
    assert_eq!(result.failed_ids, ids(&[FIRST, THIRD]));
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
        "[aria-mcp] sensitivity read-under-grant rerun failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa grant=bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",
    ]);
    assert_eq!(reruns, 2);
}

#[test]
fn admit_with_rerun_names_no_grant_when_a_rerun_fails_without_one() {
    let result = admit_with_rerun(
        vec![candidate(FIRST, Restricted)], estate(), None,
        |_| -> Result<(), ()> { Err(()) },
        |_| -> Result<Vec<ReadUnderGrantCandidate>, &str> { Err("rerun failed") },
    );
    assert!(result.admitted.is_empty());
    assert_eq!(result.lines, vec![
        "[aria-mcp] sensitivity read-under-grant audit failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa drawer=cccccccc-cccc-4ccc-8ccc-cccccccccccc grant=none",
        "[aria-mcp] sensitivity read-under-grant rerun failed: estate=aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa grant=none",
    ]);
}

