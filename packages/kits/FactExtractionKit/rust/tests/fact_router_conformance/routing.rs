// codechi:test zit
use super::support::{check, config, json, records};
use fact_extraction_kit::{
    record_bytes, route_record, signal_boundaries, signal_byte, FactRouterCurves, FactRouterGroup, FactRouterThresholdMode,
};
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn score_bytes_match_the_boundary_vector() {
    // Bit patterns, as Swift reads them, so neither port depends on its JSON float parsing.
    let vector = json("signal_quant_v1.json");
    let bits = |hex: &Value| u64::from_str_radix(hex.as_str().unwrap(), 16).unwrap();
    let ours: Vec<u64> = signal_boundaries().iter().map(|b| b.to_bits()).collect();
    let want: Vec<u64> = vector["boundary_bits"].as_array().unwrap().iter().map(bits).collect();
    assert_eq!(ours, want);
    for probe in vector["probe_bits"].as_array().unwrap() {
        let p = f64::from_bits(bits(&probe[0]));
        assert_eq!(signal_byte(p) as u64, probe[1].as_u64().unwrap(), "byte of {p}");
    }
}

#[test]
fn every_fixture_score_encodes_to_its_byte() {
    let parity = json("kgf_router_parity_v2.json");
    let mut count = 0;
    for group in parity["groups"].as_object().unwrap().values() {
        for row in group["records"].as_array().unwrap() {
            for by_t in row["scores"].as_object().unwrap().values() {
                for score in by_t.as_object().unwrap().values() {
                    assert_eq!(signal_byte(score["p"].as_f64().unwrap()) as u64, score["byte"].as_u64().unwrap());
                    count += 1;
                }
            }
        }
    }
    assert!(count > 4000);
}

#[test]
fn the_fixture_routes_exactly_in_both_modes() {
    let config = config();
    let mut checked = 0;
    for (group, row, bytes) in records() {
        for mode in FactRouterThresholdMode::ALL {
            let output = route_record(&bytes, &BTreeMap::new(), &config.groups[&group], mode, config.ceiling);
            check(&output, &row["expected"][mode.name()], &format!("{} {}", row["record"], mode.name()));
            checked += 1;
        }
    }
    // 50 validation and 5 edge records per group, two modes each.
    assert_eq!(checked, 220);
}

#[test]
fn the_ceiling_is_not_a_fill() {
    let config = config();
    for (group, row, bytes) in records() {
        let output =
            route_record(&bytes, &BTreeMap::new(), &config.groups[&group], FactRouterThresholdMode::Bins, config.ceiling);
        let candidates = output.bins.values().filter(|b| b.is_some()).count();
        // Every candidate is sent up to the ceiling, never more, and nothing else is.
        assert_eq!(output.send.len(), candidates.min(config.ceiling), "{}", row["record"]);
        match row["kind"].as_str().unwrap() {
            "edge:no_candidates" => assert!(output.send.is_empty()),
            "edge:more_than_ten" => assert!(output.send.len() == 10 && candidates == 14),
            "edge:bin3_only" => assert!(output.send.len() == 4 && output.send.iter().all(|r| r.bin == 3)),
            _ => {}
        }
    }
}

#[test]
fn each_candidate_lands_in_one_bin() {
    let config = config();
    for (group, _, bytes) in records() {
        for mode in FactRouterThresholdMode::ALL {
            let output = route_record(&bytes, &BTreeMap::new(), &config.groups[&group], mode, 64);
            let b = output.bitmaps;
            assert!(b[0] & b[1] == 0 && b[0] & b[2] == 0 && b[1] & b[2] == 0);
            assert_eq!((b[0] | b[1] | b[2]).count_ones() as usize, output.bins.values().filter(|b| b.is_some()).count());
            let mut sent: Vec<&String> = output.send.iter().map(|r| &r.template).collect();
            sent.sort();
            sent.dedup();
            assert_eq!(sent.len(), output.send.len());
        }
    }
}

#[test]
fn record_bytes_take_each_variants_best_span_and_the_trusted_variants_first_best_span() {
    let s = |v: &str| v.to_string();
    let table = || BTreeMap::from([(s("a"), vec![1u16; 256]), (s("b"), vec![1u16; 256])]);
    let cuts = || BTreeMap::from([(s("a"), 1u8), (s("b"), 1u8)]);
    let group = FactRouterGroup::new(
        vec![s("a"), s("b")],
        vec![s("t"), s("x")],
        BTreeMap::from([(s("a"), s("t")), (s("b"), s("x"))]),
        BTreeMap::from([(s("t"), cuts()), (s("x"), cuts())]),
        Some(FactRouterCurves { tables: BTreeMap::from([(s("t"), table()), (s("x"), table())]), k: 1, k_floor: 1 }),
    )
    .unwrap();
    let span = |pairs: &[(&str, f64)]| pairs.iter().map(|(t, p)| (s(t), *p)).collect::<BTreeMap<_, _>>();
    let probabilities = BTreeMap::from([
        (s("t"), vec![span(&[("a", 0.2), ("b", 0.9)]), span(&[("a", 0.7), ("b", 0.1)]), span(&[("a", 0.7)])]),
        (s("x"), vec![span(&[("a", 0.95)]), span(&[("b", 0.4)]), span(&[("b", 0.4)])]),
    ]);
    let record = record_bytes(&probabilities, &group);
    assert_eq!(
        record.bytes,
        BTreeMap::from([
            (s("t"), BTreeMap::from([(s("a"), signal_byte(0.7)), (s("b"), signal_byte(0.9))])),
            (s("x"), BTreeMap::from([(s("a"), signal_byte(0.95)), (s("b"), signal_byte(0.4))])),
        ])
    );
    // a: the trusted t ties at 0.7 on spans 1 and 2, the first wins; b: x skips span 0, which does not score it.
    assert_eq!(record.trusted_spans, BTreeMap::from([(s("a"), 1), (s("b"), 1)]));
    assert_eq!(record.trusted_probabilities, BTreeMap::from([(s("a"), 0.7), (s("b"), 0.4)]));
}
