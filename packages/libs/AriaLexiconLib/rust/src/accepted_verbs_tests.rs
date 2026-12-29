// codechi:test zit
use super::*;

// Every row of the acceptance matrix, checked against architecture
// spec section 7.2 (SPEC C-3).
#[test]
fn acceptance_matrix() {
    use Verb::*;
    assert_eq!(accepted_verbs(Noun::Drawer),
               vec![Capture, Reanchor, Mutate, Withdraw, Expunge, Recall]);
    assert_eq!(accepted_verbs(Noun::Tunnel),
               vec![Capture, Mutate, Withdraw, Expunge, Recall]);
    assert_eq!(accepted_verbs(Noun::KgFact),
               vec![Mutate, Withdraw, Expunge, Recall]);
    assert!(accepted_verbs(Noun::Vector).is_empty());
    assert_eq!(accepted_verbs(Noun::DiaryEntry), vec![Recall]);
    assert_eq!(accepted_verbs(Noun::Proposal),
               vec![Propose, Mutate, Withdraw, Expunge, Recall]);
    assert_eq!(accepted_verbs(Noun::Association),
               vec![Associate, Mutate, Expunge, Recall]);
    assert_eq!(accepted_verbs(Noun::LearnedReference),
               vec![Learn, Mutate, Withdraw, Expunge, Recall]);
}
