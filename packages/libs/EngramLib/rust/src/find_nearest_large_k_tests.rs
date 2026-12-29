// codechi:test zit
use super::{Engram, EngramLib};

#[test]
fn find_nearest_k_max_returns_all_candidates() {
    let probe = Engram::ZERO;
    let candidates = [
        Engram::new(0b111, 0, 0, 0),
        Engram::new(0b1, 0, 0, 0),
        Engram::new(0b11, 0, 0, 0),
    ];
    let result = std::panic::catch_unwind(|| {
        EngramLib::find_nearest(&probe, &candidates, usize::MAX)
    });
    assert!(result.is_ok(), "find_nearest must not panic for usize::MAX");
    let matches = result.unwrap();
    assert_eq!(matches.len(), 3);
    assert_eq!(
        matches.iter().map(|m| (m.index, m.distance)).collect::<Vec<_>>(),
        vec![(1, 1), (2, 2), (0, 3)]
    );
}

#[test]
fn session_find_nearest_k_max_returns_all_candidates() {
    let probe = Engram::ZERO;
    let candidates = [
        Engram::new(0b111, 0, 0, 0),
        Engram::new(0b1, 0, 0, 0),
        Engram::new(0b11, 0, 0, 0),
    ];
    let result = std::panic::catch_unwind(|| {
        EngramLib::session().find_nearest(&probe, &candidates, usize::MAX)
    });
    assert!(result.is_ok(), "session find_nearest must not panic for usize::MAX");
    let matches = result.unwrap();
    assert_eq!(matches.len(), 3);
    assert_eq!(
        matches.iter().map(|m| (m.index, m.distance)).collect::<Vec<_>>(),
        vec![(1, 1), (2, 2), (0, 3)]
    );
}
