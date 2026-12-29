// codechi:test zit
use serde_json::Value;
use super::lora_scale;

fn bits(value: &Value) -> Vec<u16> {
    value.as_array().unwrap().iter().map(|bits| u16::try_from(bits.as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn scale_matches_the_shared_vectors() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/lora_scale_v1.json");
    let vectors: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(vectors["schema"], "lora-scale-v1");
    let rows = vectors["rows"].as_array().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        let rank = u32::try_from(row["rank"].as_u64().unwrap()).unwrap();
        assert_eq!(lora_scale(&bits(&row["input"]), row["alpha"].as_f64().unwrap(), rank), bits(&row["expected"]),
            "{}", row["case"]);
    }
}
