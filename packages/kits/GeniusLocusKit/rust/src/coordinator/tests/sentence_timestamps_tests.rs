// codechi:test zut
//! How `EstateCoordinator::sentence_timestamps` maps sentences to piece timestamps.

#[test]
fn sentence_timestamps_map_by_offset() {
    let pieces = vec![
        ("Alpha fact one. Alpha fact two.".to_string(), 1_000_000.0),
        ("Beta fact three.".to_string(), 2_000_000.0),
    ];
    let separator = "\n\n";
    let combined = pieces
        .iter()
        .map(|p| p.0.as_str())
        .collect::<Vec<_>>()
        .join(separator);
    let sentences = vec![
        "Alpha fact one.".to_string(),
        "Alpha fact two.".to_string(),
        "Beta fact three.".to_string(),
    ];
    let ts = super::EstateCoordinator::sentence_timestamps(
        &sentences, &pieces, separator, &combined);
    assert_eq!(ts, Some(vec![1_000_000.0, 1_000_000.0, 2_000_000.0]));
}

#[test]
fn sentence_timestamps_fail_quiet() {
    let pieces = vec![("Alpha.".to_string(), 1.0)];
    let ts = super::EstateCoordinator::sentence_timestamps(
        &["Missing sentence.".to_string()], &pieces, "\n\n", "Alpha.");
    assert_eq!(ts, None);
}
