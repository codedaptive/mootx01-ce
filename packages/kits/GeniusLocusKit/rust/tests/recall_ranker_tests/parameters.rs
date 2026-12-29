// codechi:test zit
use std::collections::HashMap;

use genius_locus_kit::recall::RecallShape;
use genius_locus_kit::recall_ranker::{self, RecallFormula};

#[test]
fn parameters_resolve_defaults_then_manifest_then_shape() {
    let manifest: HashMap<String, f32> = [("k".to_string(), 10.0), ("bonusTop5".to_string(), 0.5)].into_iter().collect();
    let shape: HashMap<String, f32> = [("bonusTop5".to_string(), 0.9)].into_iter().collect();
    let table = recall_ranker::parameters(RecallFormula::RankConsensus, &manifest, &shape);
    assert_eq!(table["k"], 10.0);
    assert_eq!(table["bonusTop5"], 0.9);
    assert_eq!(table["bonusTop10"], 0.02, "an untouched key keeps the formula default");
    assert_eq!(RecallShape::new(HashMap::new(), None).with_formula("logBlend").resolved_formula(), Some(RecallFormula::LogBlend));
    assert_eq!(RecallShape::new(HashMap::new(), None).with_formula("no-such-formula").resolved_formula(), None);
    for f in RecallFormula::ALL { assert_eq!(RecallFormula::parse(f.as_str()), Some(f)); }
}
