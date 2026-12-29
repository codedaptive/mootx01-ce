//! The whole-code-space check of one Python regex class predicate against the oracle's
//! ranges.

use super::support::{cases, load_sections};

/// Check positives and negatives over every code point, retaining bounded diagnostics.
pub(super) fn check_regex_class(section: &str, predicate: fn(char) -> bool) {
    let sections = load_sections();
    let rows = cases(sections, section);
    let row = &rows[0];
    assert_eq!(row["input"]["start"], 0);
    assert_eq!(row["input"]["end"], 0x110000);
    assert_eq!(row["expected"]["unicode"], "17.0.0");
    let ranges: Vec<(u32, u32)> = row["expected"]["ranges"]
        .as_array()
        .expect("class ranges")
        .iter()
        .map(|range| {
            (
                u32::try_from(range[0].as_u64().expect("range start")).expect("u32 start"),
                u32::try_from(range[1].as_u64().expect("range end")).expect("u32 end"),
            )
        })
        .collect();
    let mut range_index = 0;
    let mut mismatches = 0;
    let mut positives = 0u64;
    let mut negatives = 0u64;
    let mut examples = Vec::new();
    for cp in 0..0x110000 {
        while range_index < ranges.len() && ranges[range_index].1 < cp {
            range_index += 1;
        }
        let want = range_index < ranges.len() && ranges[range_index].0 <= cp;
        let Some(c) = char::from_u32(cp) else {
            // Surrogates cannot be helper inputs and must not be accepted by Python.
            assert!(!want);
            continue;
        };
        if want {
            positives += 1;
        } else {
            negatives += 1;
        }
        let got = predicate(c);
        if got != want {
            mismatches += 1;
            if examples.len() < 20 {
                examples.push(format!("U+{cp:04X}: got {got}, want {want}"));
            }
        }
    }
    assert_eq!(
        positives,
        row["expected"]["count"].as_u64().expect("class count")
    );
    assert_eq!(positives + negatives, 0x110000 - 0x800);
    assert_eq!(
        mismatches,
        0,
        "G-16 {section}: {mismatches} differing code points; {}",
        examples.join("; ")
    );
}
