// codechi:test zit
//! G16 behaviour tests for the passage views.

use super::build_views::build_views;
use super::order_reducer::order_reducer;
use super::skim::skim;

#[test]
fn passage_views_keep_ignore_case_dependencies_whole() {
    // Python views._groups and views.build_views use re.IGNORECASE for
    // dependent openings and positional phrases. Each source is one group,
    // although the query matches only its second paragraph.
    for source in [
        "ordinary detail\n\nİt matters to needle.",
        "ordinary detail\n\nſource evidence for needle.",
        "ordinary detail\n\nprevıous item mentions needle.",
    ] {
        let pair = build_views(source, "needle", 1).unwrap();
        for view in [&pair.plain, &pair.ordered] {
            assert_eq!(view.text, source);
            assert_eq!(view.full_text, source);
            assert!(view.continuation.is_empty());
            assert_eq!(view.group_order, vec![0]);
            assert_eq!(view.spans, vec![[0, source.chars().count()]]);
            assert_eq!(view.returned_bytes, source.len());
            assert!(view.complete);
            assert!(!view.budget_honored);
        }
        assert_eq!(order_reducer(source, "needle"), source);
        assert_eq!(skim(source, "needle", 1, true).unwrap(), pair.ordered);
        assert_eq!(skim(source, "needle", 1, false).unwrap(), pair.plain);
    }
}
