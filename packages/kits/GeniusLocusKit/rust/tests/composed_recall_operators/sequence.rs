// codechi:test zit
// The sequencing operators: order rows, split rows into units, order units.

use genius_locus_kit::composed_recall_operators::{self as ops, ComposedRow, ComposedUnit, SequenceKey, SplitRule};

use super::support::load;
use super::whole_seconds::{member_ids, whole_seconds_rows, whole_seconds_unit};

#[test]
fn order_event_time_and_chain_position() {
    let f = load();
    for c in &f.operators.order {
        let out = ops::order(&f.rows(&c.rows), c.key, &f.tunnels(&c.tunnels), c.newest_first);
        let keys: Vec<String> = out.iter().map(|r| f.key(&r.id)).collect();
        assert_eq!(keys, c.expected, "{}", c.name);
    }
}

#[test]
fn split_whole_time_gap_chain_break_room_change() {
    let f = load();
    for c in &f.operators.split {
        let units = ops::split(&f.rows(&c.rows), c.rule, &f.tunnels(&c.tunnels));
        assert_eq!(f.keys(&units), c.expected, "{}", c.name);
        for u in &units {
            assert_eq!(u.first_time, u.members.iter().map(|m| m.event_time).min().unwrap(), "{}: first_time", c.name);
            assert_eq!(u.last_time, u.members.iter().map(|m| m.event_time).max().unwrap(), "{}: last_time", c.name);
            assert!(u.scores.is_empty() && u.replaced_by.is_none(), "{}: a new unit is unscored", c.name);
        }
    }
}

#[test]
fn order_units_by_first_or_last_time() {
    let f = load();
    for c in &f.operators.order_units {
        let units: Vec<ComposedUnit> = c.units.iter().map(|u| f.unit(u)).collect();
        let out = ops::order_units(&units, c.by, c.newest_first);
        assert_eq!(f.keys(&out), c.expected, "{}", c.name);
    }
}

// TimeGap splits only on a gap strictly greater than `seconds`, measured in seconds.
#[test]
fn split_time_gap_counts_seconds() {
    let row = |id: &str, event_time: i64| ComposedRow {
        id: id.to_string(),
        event_time,
        wing: "w".to_string(),
        room: "r".to_string(),
    };
    let rows = vec![row("r0", 1_700_000_000), row("r1", 1_700_000_059), row("r2", 1_700_000_119)];
    let units = ops::split(&rows, SplitRule::TimeGap { seconds: 59 }, &[]);
    let ids: Vec<Vec<&str>> = units.iter().map(|u| u.members.iter().map(|m| m.id.as_str()).collect()).collect();
    assert_eq!(ids, vec![vec!["r0", "r1"], vec!["r2"]]);
}

// Millisecond event times split on whole-second gaps, floored toward minus infinity.
#[test]
fn split_compares_whole_seconds() {
    let f = load();
    for c in &f.operators.whole_seconds.split {
        let units = ops::split(&whole_seconds_rows(&c.rows), c.rule, &[]);
        assert_eq!(member_ids(&units), c.expected, "{}", c.name);
    }
}

// Rows in one whole second tie on event time and order by id.
#[test]
fn order_compares_whole_seconds() {
    let f = load();
    for c in &f.operators.whole_seconds.order {
        let out = ops::order(&whole_seconds_rows(&c.rows), SequenceKey::EventTime {}, &[], c.newest_first);
        let ids: Vec<String> = out.iter().map(|r| r.id.clone()).collect();
        assert_eq!(ids, c.expected, "{}", c.name);
    }
}

// Units whose times fall in one whole second tie and order by first member id.
#[test]
fn order_units_compares_whole_seconds() {
    let f = load();
    for c in &f.operators.whole_seconds.order_units {
        let units: Vec<ComposedUnit> = c.units.iter().map(|u| whole_seconds_unit(u)).collect();
        assert_eq!(member_ids(&ops::order_units(&units, c.by, c.newest_first)), c.expected, "{}", c.name);
    }
}
