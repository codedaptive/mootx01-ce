// codechi:test zut
//! The PostgreSQL LIKE pattern translation (`postgres_like_pattern`), without a server.

use super::*;

#[test]
fn postgres_like_pattern_folds_literals_and_escapes_with_backslash() {
    assert_eq!(postgres_like_pattern("A_c%", None).as_deref(), Some("a_c%"));
    assert_eq!(postgres_like_pattern(r"a\c", None).as_deref(), Some(r"a\\c"));
    assert_eq!(postgres_like_pattern("a!%c!_!!", Some('!')).as_deref(), Some(r"a\%c\_!"));
    assert_eq!(postgres_like_pattern("abc!", Some('!')), None);
    assert_eq!(postgres_like_pattern("a_c", Some('_')).as_deref(), Some("ac"));
    assert_eq!(postgres_like_pattern("ÉA%", None).as_deref(), Some("Éa%"));
}
