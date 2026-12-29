// codechi:test zut
use super::*;

/// Every release-path curl starts as the models fetch's does: `-q` first,
/// https only (redirects included), and `CURL_TIMEOUTS`.
#[test]
fn release_curl_is_pinned_to_https_with_the_give_up_bounds() {
    let cmd = release_curl();
    let args: Vec<&str> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
    assert_eq!(args.first(), Some(&"-q"));
    assert!(args.windows(4).any(|w| w == ["--proto", "=https", "--proto-redir", "=https"]), "{args:?}");
    assert!(args.windows(CURL_TIMEOUTS.len()).any(|w| w == CURL_TIMEOUTS), "{args:?}");
}
