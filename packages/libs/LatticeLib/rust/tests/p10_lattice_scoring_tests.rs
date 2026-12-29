// codechi:test zit
use lattice_lib::lattice_scoring::{label_set, LatticeLabel, LatticeLabelCatalog, LatticeScore,
    LatticeScoreDisposition, LatticeScoreKind, LatticeScoreRequest, LatticeScoreResult};

#[test]
fn catalog_is_ordered_and_task_scoped() {
    let catalog = label_set(3, "en").unwrap();
    assert!(!catalog.labels.is_empty());
    assert!(catalog.labels.windows(2).all(|pair| pair[0].label_id < pair[1].label_id));
    assert!(catalog.labels.iter().all(|label| label.label_id.starts_with("fdc:") && !label.descriptive_text.is_empty()));
    assert_eq!(catalog.lattice_digest.len(), 64);
}

#[test]
fn malformed_and_partial_model_outputs_never_count_as_scored() {
    let catalog = LatticeLabelCatalog::new("test-catalog", &"a".repeat(64), "en", 3, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
        LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()]),
    ]);
    let request = LatticeScoreRequest::new("source-v1", "technology", "500", catalog, 2, 2);
    let valid = LatticeScoreResult::validate(&request, "package", "fdc-v1", "qualified-fdc-en",
        vec![LatticeScore::new("600", 0.9, LatticeScoreKind::Sigmoid),
             LatticeScore::new("500", 0.2, LatticeScoreKind::Sigmoid)],
        vec!["fdc:500".into(), "fdc:600".into()], false);
    assert_eq!(valid.disposition, LatticeScoreDisposition::Scored);
    assert_eq!(valid.scores[0].code, "600");
    let unknown = LatticeScoreResult::validate(&request, "package", "fdc-v1", "qualified-fdc-en",
        vec![LatticeScore::new("999", 0.9, LatticeScoreKind::Sigmoid)], vec!["fdc:999".into()], false);
    assert_eq!(unknown.disposition, LatticeScoreDisposition::Abstained);
    let nan = LatticeScoreResult::validate(&request, "package", "fdc-v1", "qualified-fdc-en",
        vec![LatticeScore::new("600", f64::NAN, LatticeScoreKind::Sigmoid)], vec!["fdc:600".into()], false);
    assert_eq!(nan.disposition, LatticeScoreDisposition::Abstained);
    let partial = LatticeScoreResult::validate(&request, "package", "fdc-v1", "qualified-fdc-en",
        vec![LatticeScore::new("600", 0.9, LatticeScoreKind::Sigmoid)], vec!["fdc:600".into()], true);
    assert_eq!(partial.disposition, LatticeScoreDisposition::Partial);
}
