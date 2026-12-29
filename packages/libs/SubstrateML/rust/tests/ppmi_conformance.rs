// codechi:test zit
use substrate_ml::ppmi::{self, DirectedPairCount, PPMIRequest};

const FIXTURE: &str = include_str!("../../Tests/SharedVectors/ppmi_hand_computed.tsv");

fn fixture() -> (PPMIRequest, Vec<(String, String, f64)>) {
    let mut alpha = 0.75;
    let mut keep = 32;
    let mut work_limit = 1_000_000;
    let mut counts = Vec::new();
    let mut expected = Vec::new();
    for line in FIXTURE.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let fields: Vec<_> = line.split('|').collect();
        match fields[0] {
            "alpha" => alpha = fields[1].parse().unwrap(),
            "keep" => keep = fields[1].parse().unwrap(),
            "workLimit" => work_limit = fields[1].parse().unwrap(),
            "pair" => counts.push(DirectedPairCount { source_term_id: fields[1].into(),
                context_term_id: fields[2].into(), count: fields[3].parse().unwrap() }),
            "expected" => expected.push((fields[1].into(), fields[2].into(), fields[3].parse().unwrap())),
            unknown => panic!("unknown PPMI fixture row kind: {unknown}"),
        }
    }
    let mut request = PPMIRequest::new(counts);
    request.alpha = alpha;
    request.keep = keep;
    request.work_limit = work_limit;
    (request, expected)
}

#[test]
fn hand_computed_directed_smoothed_matrix_matches_shared_fixture() {
    let (request, expected) = fixture();
    let result = ppmi::neighbours(&request).unwrap();
    assert!(result.completed);
    assert_eq!(result.reason, None);
    assert_eq!(result.consumed_work, 10);
    assert_eq!(result.neighbours["term-a"].iter().map(|row| row.term_id.as_str()).collect::<Vec<_>>(),
        vec!["ctx-a", "ctx-b"]);
    assert_eq!(result.neighbours["term-x"].iter().map(|row| row.term_id.as_str()).collect::<Vec<_>>(),
        vec!["ctx-d"]);
    assert!(!result.neighbours.contains_key("term-empty"));
    assert!(!result.neighbours.get("term-a").unwrap().iter().any(|row| row.term_id == "ctx-zero"));
    for (source, context, expected_score) in expected {
        let actual = result.neighbours[&source].iter().find(|row| row.term_id == context).unwrap().score;
        assert!((actual - expected_score).abs() < 1e-12, "{source}->{context}: {actual} != {expected_score}");
    }
}

#[test]
fn bounded_work_returns_no_partial_neighbor_set() {
    let (request, _) = fixture();
    let mut bounded = PPMIRequest::new(request.counts);
    bounded.keep = request.keep;
    bounded.alpha = request.alpha;
    bounded.work_limit = 3;
    let result = ppmi::neighbours(&bounded).unwrap();
    assert!(!result.completed);
    assert_eq!(result.reason.as_deref(), Some("workLimit"));
    assert!(result.neighbours.is_empty());
    assert_eq!(result.consumed_work, 3);
}

#[test]
fn payload_encoding_rounds_half_away_and_clamps_to_nonnegative_int16() {
    assert_eq!(ppmi::encode(0.0005).unwrap(), 1);
    assert_eq!(ppmi::encode(1.2345).unwrap(), 1_235);
    assert_eq!(ppmi::encode(100.0).unwrap(), i16::MAX);
    assert!(ppmi::encode(-0.001).is_err());
    assert!(ppmi::encode(f64::INFINITY).is_err());
}
