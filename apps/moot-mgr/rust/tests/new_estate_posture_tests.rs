// codechi:test rit
// new_estate_posture_tests.rs (unit group) — the refusal texts of a new admin SQLite estate
// (BUG-9; R-298 amends S-209). This test only formats errors: it takes no catalog seam, no
// lock and no scratch directory. The posture rule, the key custody and every gate that
// writes an estate or starts a host are in tests/integration/new_estate_posture_tests.rs.
//
// Names (R-14): the test carries the snake_case name of its Swift twin in
// NewEstatePostureTests.swift.

use std::path::PathBuf;

use genius_locus_kit::estate_catalog::EstateCatalogError;
use moot_mgr::estate_admin::AdminError;

// ─── The refusal texts ───

#[test]
fn refusal_text_is_pinned() {
    assert_eq!(
        AdminError::EstateKeyUnavailable { reason: "malformed key item".to_string() }.detail(),
        "estate key unavailable: malformed key item; no estate was created"
    );
    assert_eq!(
        AdminError::InsideInstallTree {
            refusal: EstateCatalogError::InsideInstallTree {
                path: PathBuf::from("/x/.mootx01/estates"),
                tree: PathBuf::from("/x/.mootx01"),
            },
        }.detail(),
        "refused: /x/.mootx01/estates is inside /x/.mootx01, which uninstall removes; choose a path outside it"
    );
}
