// codechi:test zut
//! The failure text for a `convert` binary that is not built.

use std::path::Path;

use super::support::missing_binary_message;

/// Pins the missing-binary failure text on a path that does not exist. The text
/// names `make test-convert-cli`, the target that builds the example and then runs
/// these tests, so a caller who sees the failure knows what to run.
#[test]
fn a_missing_binary_message_names_the_make_target() {
    let bin = Path::new("/nonexistent/examples/convert");
    assert!(!bin.exists(), "the fixture path must not exist");
    assert_eq!(
        missing_binary_message(bin),
        "convert example not built at /nonexistent/examples/convert; run `make test-convert-cli`, \
         which builds it before running these tests"
    );
}
