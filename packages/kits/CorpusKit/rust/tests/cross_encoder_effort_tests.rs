// codechi:test zit
//! The recall effort level table: each level's pool / head / spans, `Low`
//! equal to the packaged profile's limits, the wire spellings, and an
//! unknown spelling read as no level.

use corpus_kit::encoder::{CrossEncoderEffort, CrossEncoderProfile};

#[test]
fn each_levels_taken_scored_and_spans() {
    let rows: Vec<String> = CrossEncoderEffort::ALL
        .iter()
        .map(|l| format!("{} {} {} {}", l.as_str(), l.pool(), l.head(), l.spans()))
        .collect();
    assert_eq!(rows, ["low 50 30 3", "medium 100 60 3", "high 150 100 3", "ultra 512 300 3"]);
}

#[test]
fn low_is_exactly_the_packaged_profiles_limits() {
    let p = CrossEncoderProfile::minilm_l6();
    let low = CrossEncoderEffort::Low;
    assert_eq!((low.pool(), low.head(), low.spans()), (p.pool, p.head, p.spans));
}

#[test]
fn the_wire_spellings_read_back_and_anything_else_is_no_level() {
    for level in CrossEncoderEffort::ALL {
        assert_eq!(CrossEncoderEffort::parse(level.as_str()), Some(level));
    }
    for text in ["", "LOW", "Low", "max", " low", "extreme"] {
        assert_eq!(CrossEncoderEffort::parse(text), None);
    }
    assert_eq!(CrossEncoderEffort::SPELLED_LIST, "low, medium, high or ultra");
}
