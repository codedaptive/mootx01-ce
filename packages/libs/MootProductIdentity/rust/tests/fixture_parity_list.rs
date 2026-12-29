// codechi:test zut
// Gap-vector check of the fixture parity list scanner. The check against the
// crate's real sources is in tests/integration/fixture_parity_list.rs.

use std::collections::BTreeSet;

use crate::fixture_parity_list_scan::{declared_consts, duplicate_consts, gaps};

#[test]
fn parity_list_scan_reports_each_gap() {
    let sources = vec![
        r#"
pub const ROOT: &str = "root";
pub mod nested {
    pub const NESTED: &str = "nested";
    pub const Z_UNLISTED: &str = "z";
    // pub const COMMENTED: &str = "ignored";
    /// pub const DOCUMENTED: &str = "ignored";
    pub(crate) const CRATE_ONLY: &str = "ignored";
    const PRIVATE: &str = "ignored";
    pub static STATIC: &str = "ignored";
}
"#.to_string(),
        r#"
pub const A_UNLISTED: &str = "a";
pub const MULTILINE: &str =
    "multiline";
pub const fn helper() -> u8 { 1 }
"#.to_string(),
        r#"
pub mod first {
    pub const TWICE: &str = "first";
}
pub mod second {
    pub const TWICE: &str = "second";
}
"#.to_string(),
    ];
    let listed = BTreeSet::from(["ROOT", "NESTED", "MULTILINE", "TWICE", "Z_UNDECLARED", "A_UNDECLARED"]);
    let declared = declared_consts(&sources);

    assert_eq!(
        declared,
        BTreeSet::from([
            "A_UNLISTED".to_string(),
            "MULTILINE".to_string(),
            "NESTED".to_string(),
            "ROOT".to_string(),
            "TWICE".to_string(),
            "Z_UNLISTED".to_string(),
        ])
    );
    assert_eq!(
        gaps(&declared, &listed),
        (
            vec!["A_UNLISTED".to_string(), "Z_UNLISTED".to_string()],
            vec!["A_UNDECLARED".to_string(), "Z_UNDECLARED".to_string()],
        )
    );
    assert_eq!(duplicate_consts(&sources), vec!["TWICE".to_string()]);
}
