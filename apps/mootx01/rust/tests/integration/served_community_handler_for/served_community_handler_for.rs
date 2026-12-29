//! `served_community_handler_for`: a non-resident serve gets no handler and
//! creates no layout folder in a scratch directory.

use mootx01_cli::test_support::ScratchDir;
use mootx01_cli::test_support::commands::served_community_handler_for;

#[test]
fn non_resident_serve_has_no_handler_and_creates_no_layout() {
    let directory = ScratchDir::new("non-resident-community-handler");
    let layout = directory.join("community-daemon");
    assert!(!layout.exists());

    let result = served_community_handler_for(false, &directory.join("estate.sqlite"), &layout);

    assert!(matches!(result, Ok(None)));
    assert!(!layout.exists());
}
