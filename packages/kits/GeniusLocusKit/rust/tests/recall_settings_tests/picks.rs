// codechi:test zit
use genius_locus_kit::cross_encoder_stage as stage;
use genius_locus_kit::recall_settings::CandidatePick;

#[test]
fn both_picks_order_the_shared_cross_port_fixture_exactly() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/cross_encoder_pool_pick_fixture.json");
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let rows: Vec<stage::PoolRow> = fixture["rows"].as_array().unwrap().iter().map(|row| stage::PoolRow {
        id: row["id"].as_str().unwrap().to_string(),
        lane_ranks: row["ranks"].as_object().unwrap().iter()
            .map(|(lane, rank)| (lane.clone(), rank.as_u64().unwrap() as usize)).collect(),
        raw: row["raw"].as_f64().map_or(f32::NAN, |v| v as f32),
    }).collect();
    let expected = |key: &str| -> Vec<String> {
        fixture[key].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
    };
    assert_eq!(stage::pool_order(&rows, CandidatePick::Legacy), expected("expected_legacy"));
    assert_eq!(stage::pool_order(&rows, CandidatePick::Score), expected("expected_score"));
    let reversed: Vec<stage::PoolRow> = rows.iter().rev().cloned().collect();
    assert_eq!(stage::pool_order(&reversed, CandidatePick::Legacy), expected("expected_legacy"));
    assert_eq!(stage::pool_order(&reversed, CandidatePick::Score), expected("expected_score"));
    assert_eq!(fixture["pool"], 5);
}
