// codechi:test rit
use std::collections::BTreeMap;

use genius_locus_kit::wing_lexicon_expansion::WingLexiconExpansion;
use substrate_ml::ppmi::PPMINeighbour;

#[test]
fn expansion_is_opt_in_deterministic_and_bounded() {
    let query = "server timeout";
    let neighbours = BTreeMap::from([
        ("server".to_string(), vec![
            PPMINeighbour { term_id: "backend".into(), score: 0.8 },
            PPMINeighbour { term_id: "service".into(), score: 0.8 },
        ]),
        ("timeout".to_string(), vec![
            PPMINeighbour { term_id: "service".into(), score: 0.9 },
            PPMINeighbour { term_id: "slow".into(), score: 0.7 },
        ]),
    ]);
    let disabled = WingLexiconExpansion::expand(query, &neighbours, Some("g-17"), 0, 64);
    assert_eq!(disabled.text, query);
    assert!(disabled.added_terms.is_empty());
    assert_eq!(disabled.generation, None);

    let bounded = WingLexiconExpansion::expand(query, &neighbours, Some("g-17"), 2, 64);
    assert_eq!(bounded.text, "server timeout service backend");
    assert_eq!(bounded.added_terms, vec!["service", "backend"]);
    assert_eq!(bounded.generation.as_deref(), Some("g-17"));

    let byte_bounded = WingLexiconExpansion::expand(query, &neighbours, Some("g-17"), 8, query.len() + 1);
    assert_eq!(byte_bounded.text, query);
    assert!(byte_bounded.added_terms.is_empty());
    assert_eq!(byte_bounded.generation, None);
}
