// codechi:test zut
use std::path::Path;

use super::*;

#[test]
fn expands_tilde_under_home() {
    let home = Path::new("/tmp/mootx01-home");
    let got = expand_tilde("~/\u{0301}x", home);
    assert_eq!(got, Path::new("/tmp/mootx01-home/\u{0301}x"));
}
