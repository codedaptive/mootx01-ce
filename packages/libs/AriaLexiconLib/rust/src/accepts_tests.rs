// codechi:test zit
use super::*;

#[test]
fn accepts_agrees() {
    assert!(accepts(Noun::Drawer, Verb::Capture));
    assert!(!accepts(Noun::Drawer, Verb::Learn));
    assert!(accepts(Noun::LearnedReference, Verb::Learn));
    assert!(!accepts(Noun::Vector, Verb::Recall));
    // Propose and Associate each accept on one noun only.
    assert!(accepts(Noun::Proposal, Verb::Propose));
    assert!(!accepts(Noun::Proposal, Verb::Associate));
    assert!(accepts(Noun::Association, Verb::Associate));
    assert!(!accepts(Noun::Association, Verb::Propose));
}

#[test]
fn accepts_is_membership_everywhere() {
    for noun in Noun::ALL {
        for verb in Verb::ALL {
            assert_eq!(
                accepts(noun, verb),
                accepted_verbs(noun).contains(&verb),
                "noun {noun:?}, verb {verb:?}"
            );
        }
    }
}

#[test]
fn verb_applicability() {
    let learners: Vec<Noun> =
        Noun::ALL.iter().copied().filter(|n| accepts(*n, Verb::Learn)).collect();
    assert_eq!(learners, vec![Noun::LearnedReference]);
    let capturers: Vec<Noun> =
        Noun::ALL.iter().copied().filter(|n| accepts(*n, Verb::Capture)).collect();
    assert_eq!(capturers, vec![Noun::Drawer, Noun::Tunnel]);
}
