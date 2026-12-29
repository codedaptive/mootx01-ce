// codechi:test rit
use super::parse_bench_on;
#[cfg(not(windows))]
use crate::parse_bench::parse_bench;
use crate::mootai_test_support::arguments;

#[test]
fn the_parent_pid_is_refused_off_windows() {
    let error = parse_bench_on(arguments("--kind encoder --inputs /i --hold --parent 4242"), false).unwrap_err();
    assert!(error.contains("--parent") && error.contains("Windows-only"), "{error}");
    #[cfg(not(windows))]
    assert!(parse_bench(arguments("--kind encoder --inputs /i --hold --parent 4242")).unwrap_err().contains("Windows-only"));
}

#[test]
fn the_windows_holder_parses_its_parent_pid() {
    for flags in ["--hold --parent 4242", "--parent 4242 --hold"] {
        let parsed = parse_bench_on(arguments(&format!("--kind encoder --inputs /i {flags}")), true).unwrap();
        assert!(parsed.hold);
        assert_eq!(parsed.parent, Some(4242));
    }
}

#[test]
fn the_parent_pid_requires_a_holder() {
    let error = parse_bench_on(arguments("--kind encoder --inputs /i --parent 4242"), true).unwrap_err();
    assert!(error.contains("--parent") && error.contains("--hold"), "{error}");
}

#[test]
fn the_parent_pid_must_be_a_u32() {
    for pid in ["not-a-pid", "-1", "4294967296"] {
        let error = parse_bench_on(arguments(&format!("--kind encoder --inputs /i --hold --parent {pid}")), true).unwrap_err();
        assert!(error.contains("--parent"), "{error}");
    }
}

#[test]
fn the_parent_pid_requires_a_value() {
    let error = parse_bench_on(arguments("--kind encoder --inputs /i --hold --parent"), true).unwrap_err();
    assert!(error.contains("missing value for --parent"), "{error}");
}

/// T10 (R-218 item 1, G5): a flag takes no value. `--flag=` is the bare flag;
/// an attached non-empty value is refused.
#[test]
fn a_mootai_flag_refuses_an_attached_value() {
    assert_eq!(parse_bench_on(arguments("--kind encoder --inputs /i --stress="), false).map(|options| options.stress), Ok(true));
    for argv in ["--kind encoder --inputs /i --stress=x", "--kind encoder --inputs /i --hold=x"] {
        let got = parse_bench_on(arguments(argv), false);
        assert!(got.is_err(), "bench {argv} must be refused, got {got:?}");
    }
}
