// codechi:test zit

use super::*;

#[test]
fn the_marker_is_core_mls_own_words() {
    let refused = vec!["[com.apple.coreml:coreml] Hardware fall back after plan build failure.".to_string()];
    assert!(refusal_in(&refused).is_some());
    assert!(refusal_in(&["[com.apple.coreml:coreml] <private> class has successfully loaded the model at <private>.".into()]).is_none());
}

/// A scripted refusal is seen; a scripted clean log is not; an unreadable log is a refusal.
#[test]
fn the_scripted_log_decides() {
    let start = Instant::now();
    let refused = with_log_reader(Box::new(|_| Ok(vec!["Hardware fall back after plan build failure.".into()])), || refusal_since(start));
    assert!(refused.is_some());
    assert_eq!(with_log_reader(Box::new(|_| Ok(vec![])), || refusal_since(start)), None);
    let unreadable = with_log_reader(Box::new(|_| Err("no log".into())), || refusal_since(start)).unwrap();
    assert!(unreadable.contains("could not be read"));
}

/// Logging switched off reads empty, which must not pass for a clean
/// compile: the values that switch it off are refused at once.
#[test]
fn a_switched_off_log_is_a_refusal() {
    for off in ["disable", "DISABLE", "off", "Off"] { assert!(logging_switched_off(Some(off)), "{off}"); }
    assert!(!logging_switched_off(None) && !logging_switched_off(Some("default")));
}

#[cfg(unix)]
#[test]
fn a_canary_and_fallback_line_return_the_refusal_without_the_canary() {
    let lines = parse_log_output(
        b"notice mootx01-engine-canary-123-456-0\n[com.apple.coreml:coreml] Hardware fall back after plan build failure.\n",
        "mootx01-engine-canary-123-456-0",
    ).unwrap();
    assert_eq!(lines, ["[com.apple.coreml:coreml] Hardware fall back after plan build failure."]);
    assert!(refusal_in(&lines).is_some());
}

#[cfg(unix)]
#[test]
fn a_canary_and_clean_lines_return_no_refusal() {
    let lines = parse_log_output(
        b"notice mootx01-engine-canary-123-456-0\n[com.apple.coreml:coreml] model loaded\n",
        "mootx01-engine-canary-123-456-0",
    ).unwrap();
    assert_eq!(lines, ["[com.apple.coreml:coreml] model loaded"]);
    assert_eq!(refusal_in(&lines), None);
}

#[cfg(unix)]
#[test]
fn a_log_without_the_canary_is_unreadable() {
    let error = parse_log_output(
        b"[com.apple.coreml:coreml] model loaded\n",
        "mootx01-engine-canary-123-456-0",
    ).unwrap_err();
    assert!(error.contains("did not read back"), "{error}");
}
