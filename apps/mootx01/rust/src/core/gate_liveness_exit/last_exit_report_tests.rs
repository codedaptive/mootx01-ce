// codechi:test zut
#[test]
fn last_exit_report_is_sorted_single_line_json() {
    assert_eq!(
        crate::core::gate_liveness_exit::last_exit_report("r", "d"),
        r#"{"mode":"resident","moduleDigest":"d","outcome":"gate-liveness-exit","reason":"r"}"#
    );
}

#[test]
fn last_exit_report_escapes_quotes() {
    assert_eq!(
        crate::core::gate_liveness_exit::last_exit_report("say \"hello\"", "d"),
        r#"{"mode":"resident","moduleDigest":"d","outcome":"gate-liveness-exit","reason":"say \"hello\""}"#
    );
}
