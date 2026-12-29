use fact_extraction_kit::{FactRouterConfig, FactRouterOutput};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) fn conformance(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance").join(name)).unwrap()
}

pub(super) fn json(name: &str) -> Value {
    serde_json::from_slice(&conformance(name)).unwrap()
}

pub(super) fn config() -> FactRouterConfig {
    FactRouterConfig::parse(&conformance("kgf_router_config_v2.json"), None).unwrap()
}

pub(super) type Bytes = BTreeMap<String, BTreeMap<String, u8>>;

/// Every record of the fixture: group, row and score bytes.
pub(super) fn records() -> Vec<(String, Value, Bytes)> {
    let parity = json("kgf_router_parity_v2.json");
    let mut out = Vec::new();
    for (name, group) in parity["groups"].as_object().unwrap() {
        for row in group["records"].as_array().unwrap() {
            let bytes = row["scores"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(v, by_t)| {
                    let by_t = by_t.as_object().unwrap();
                    (v.clone(), by_t.iter().map(|(t, s)| (t.clone(), s["byte"].as_u64().unwrap() as u8)).collect())
                })
                .collect();
            out.push((name.clone(), row.clone(), bytes));
        }
    }
    out
}

pub(super) fn check(output: &FactRouterOutput, expected: &Value, label: &str) {
    let bins = expected["bins"].as_object().unwrap();
    let got: BTreeMap<String, Option<u64>> = output.bins.iter().map(|(t, b)| (t.clone(), b.map(u64::from))).collect();
    let want: BTreeMap<String, Option<u64>> = bins.iter().map(|(t, b)| (t.clone(), b.as_u64())).collect();
    assert_eq!(got, want, "{label} bins");
    let send: Vec<&str> = output.send.iter().map(|r| r.template.as_str()).collect();
    let want_send: Vec<&str> = expected["send"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
    assert_eq!(send, want_send, "{label} send");
    let detail = expected["send_detail"].as_array().unwrap();
    let got_detail: Vec<(u64, i64)> = output.send.iter().map(|r| (r.bin as u64, r.sort)).collect();
    let want_detail: Vec<(u64, i64)> =
        detail.iter().map(|d| (d["bin"].as_u64().unwrap(), d["sort"].as_i64().unwrap())).collect();
    assert_eq!(got_detail, want_detail, "{label} send bins and order values");
    let bitmaps = &expected["bitmaps"];
    let want_bitmaps = [1, 2, 3].map(|b| bitmaps[format!("bin{b}")].as_i64().unwrap());
    assert_eq!(output.bitmaps, want_bitmaps, "{label} bitmaps");
}
