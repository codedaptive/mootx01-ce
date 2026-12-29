// codechi:test zit
//! Twin of the Swift port's `ResidentFindingTests`, same vectors.

use super::ResidentFinding;
use super::ResidentFinding::*;

#[test]
fn classifies_marker_and_liveness() {
    let token = Some("57574\n123\n4242\n");
    let cases: [(bool, Option<&str>, bool, ResidentFinding); 6] = [
        (false, token, true, MarkerAbsent),
        (true, None, true, MarkerUnreadable),
        (true, Some("garbage"), true, MarkerUnreadable),
        (true, Some("57574\n"), true, MarkerWithoutToken { pid: 57574 }),
        (true, token, false, NotLive { pid: 57574 }),
        (true, token, true, Live { pid: 57574 }),
    ];
    for (exists, text, live, expected) in cases {
        assert_eq!(ResidentFinding::classify(exists, text, |_| live), expected, "{exists} {text:?} {live}");
    }
}

#[test]
fn held_by_upgrade_explanations() {
    let cases: [(Option<ResidentFinding>, &str); 6] = [
        (None, "  resident check: the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        (Some(Live { pid: 57574 }), "  resident check: the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        (Some(MarkerAbsent), "  resident check: estate.pid is absent; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        (Some(MarkerUnreadable), "  resident check: estate.pid names no pid; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        (Some(MarkerWithoutToken { pid: 57574 }), "  resident check: estate.pid names pid 57574 with no start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
        (Some(NotLive { pid: 57574 }), "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"),
    ];
    for (finding, expected) in cases {
        assert_eq!(ResidentFinding::not_serving_line(finding.as_ref(), true), expected, "{finding:?}");
    }
}

#[test]
fn serving_and_explanations() {
    let cases: [(Option<ResidentFinding>, bool, &str); 6] = [
        (None, false, "  resident check: no live resident serves this estate, so the daemon was not stopped"),
        (Some(Live { pid: 57574 }), true, "  resident check: no live resident serves this estate, so the daemon was not stopped"),
        (Some(MarkerAbsent), false, "  resident check: estate.pid is absent; no resident serves this estate, so the daemon was not stopped"),
        (Some(MarkerUnreadable), false, "  resident check: estate.pid names no pid; no resident serves this estate, so the daemon was not stopped"),
        (Some(MarkerWithoutToken { pid: 57574 }), false, "  resident check: estate.pid names pid 57574 with no start token, so it names no live resident; the daemon was not stopped"),
        (Some(NotLive { pid: 57574 }), false, "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped"),
    ];
    for (finding, serving, line) in cases {
        assert_eq!(finding.is_some_and(|f| f.serves_estate()), serving, "{finding:?}");
        assert_eq!(ResidentFinding::not_serving_line(finding.as_ref(), false), line, "{finding:?}");
    }
}
