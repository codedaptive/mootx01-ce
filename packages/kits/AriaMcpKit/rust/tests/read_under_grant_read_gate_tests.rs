// codechi:test rit
//! The read gate and ranked admission.
use std::collections::BTreeSet;

use aria_mcp::v2::read_under_grant_audit::{admit_ranked_matches, ReadGate, ReadUnderGrantCandidate};
use locus_kit::adjectives::AdjectiveSensitivity::{self, Normal, Restricted, Secret};
use locus_kit::drawer::Drawer;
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
fn drawer(id: &str, sensitivity: AdjectiveSensitivity) -> Drawer {
    let mut drawer = Drawer::new(id, "", "", "test", 0, "");
    drawer.adjective_bitmap = sensitivity.raw_value() << 6;
    drawer
}
fn served_ids(drawers: &[Drawer]) -> Vec<&str> {
    drawers.iter().map(|drawer| drawer.id.as_str()).collect()
}

#[test]
fn read_gate_admit_drawers_audits_each_id_once_and_keeps_dropping_a_failed_id() {
    let mut live = ReadGate::new(estate(), grant(), true);
    let mut inert = ReadGate::new(estate(), grant(), false);
    let first_lowercase = FIRST.to_lowercase();
    // (gate is live, drawers given, ids served, ids audited by this call); one live gate across the rows
    let rows: [(bool, Vec<Drawer>, Vec<&str>, Vec<&str>); 4] = [
        (true, vec![drawer("normal", Normal), drawer(FIRST, Restricted), drawer(SECOND, Secret)], vec!["normal", SECOND], vec![FIRST, SECOND]),
        (true, vec![drawer(SECOND, Secret), drawer(FIRST, Restricted), drawer(THIRD, Restricted)], vec![SECOND, THIRD], vec![THIRD]),
        (true, vec![drawer(&first_lowercase, Restricted)], vec![], vec![]),
        (false, vec![drawer(FIRST, Restricted)], vec![FIRST], vec![]),
    ];
    for (index, (is_live, drawers, served, audited)) in rows.into_iter().enumerate() {
        let gate = if is_live { &mut live } else { &mut inert };
        let mut written = Vec::new();
        let out = gate.admit_drawers(drawers, |item| {
            written.push(item.id.clone());
            if item.id == FIRST { Err(()) } else { Ok(()) }
        });
        assert_eq!(served_ids(&out), served, "row {index}");
        assert_eq!(written, audited, "row {index}");
    }
    assert_eq!([live.failed(FIRST), live.failed(&first_lowercase), live.failed(SECOND)], [true, true, false]);
}

#[test]
fn read_gate_admit_up_to_counts_served_drawers_and_audits_none_past_the_limit() {
    // (limit, ids served, ids audited)
    for (limit, served, audited) in [(2, vec![SECOND, THIRD], vec![FIRST, SECOND, THIRD]), (0, vec![], vec![])] {
        let mut gate = ReadGate::new(estate(), grant(), true);
        let mut written = Vec::new();
        let drawers = [drawer(FIRST, Restricted), drawer(SECOND, Secret), drawer(THIRD, Restricted), drawer("late", Restricted)];
        let out = gate.admit_up_to(drawers, limit, |item| {
            written.push(item.id.clone());
            if item.id == FIRST { Err(()) } else { Ok(()) }
        });
        assert_eq!(served_ids(&out), served, "limit {limit}");
        assert_eq!(written, audited, "limit {limit}");
    }
}

type Match = (&'static str, Option<AdjectiveSensitivity>);

struct RankedCase {
    initial: Vec<Match>,
    failing: &'static [&'static str],
    reruns: Vec<Vec<Match>>,
    served: Vec<&'static str>,
    excluded: Vec<Vec<&'static str>>,
}

#[test]
fn admit_ranked_matches_reruns_without_failed_ids_and_stops_at_the_cap() {
    let cases = [
        // The rerun without the failed match fills its place; a match with no drawer is served unaudited.
        RankedCase {
            initial: vec![("nodrawer", None), (FIRST, Some(Restricted)), ("normal", Some(Normal))],
            failing: &[FIRST],
            reruns: vec![vec![("nodrawer", None), ("normal", Some(Normal)), (SECOND, Some(Secret))]],
            served: vec!["nodrawer", "normal", SECOND],
            excluded: vec![vec![FIRST]],
        },
        // Every audit fails: three reruns, then the last result without its failed match.
        RankedCase {
            initial: vec![("fail0", Some(Restricted))],
            failing: &["fail0", "fail1", "fail2", "fail3"],
            reruns: vec![
                vec![("normal", Some(Normal)), ("fail1", Some(Restricted))],
                vec![("normal", Some(Normal)), ("fail2", Some(Restricted))],
                vec![("normal", Some(Normal)), ("fail3", Some(Restricted))],
            ],
            served: vec!["normal"],
            excluded: vec![vec!["fail0"], vec!["fail0", "fail1"], vec!["fail0", "fail1", "fail2"]],
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut reruns = case.reruns.into_iter();
        let mut excluded = Vec::new();
        let served = admit_ranked_matches(
            case.initial, estate(), grant(),
            |item: &Match| item.1.map(|sensitivity| candidate(item.0, sensitivity)),
            |item| if case.failing.contains(&item.id.as_str()) { Err(()) } else { Ok(()) },
            |failed| {
                excluded.push(failed.clone());
                reruns.next().ok_or(())
            },
        );
        assert_eq!(served.iter().map(|item| item.0).collect::<Vec<_>>(), case.served, "case {index}");
        assert_eq!(excluded, case.excluded.iter().map(|set| ids(set)).collect::<Vec<_>>(), "case {index}");
    }
}
