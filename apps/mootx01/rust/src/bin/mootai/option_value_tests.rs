// codechi:test zit
use crate::mootai_test_support::{arguments, tokens};
use crate::parse::parse;
use crate::parse_bench_on::parse_bench_on;
use std::path::PathBuf;

/// T7 (R-218 item 1): `--name=value` and `--name value` give the same value,
/// for every value option of bench and of serve.
#[test]
fn the_mootai_equals_form_and_the_separate_form_give_the_same_value() {
    let separate = parse_bench_on(arguments("--kind encoder --inputs /i --model /m --repeat 2 --gpu-first a"), false).unwrap();
    assert_eq!(parse_bench_on(arguments("--kind=encoder --inputs=/i --model=/m --repeat=2 --gpu-first=a"), false), Ok(separate));
    let separate = parse(arguments("serve --span-encoder /e --pair-scorer /s --gpu-first m")).unwrap();
    assert_eq!(parse(arguments("serve --span-encoder=/e --pair-scorer=/s --gpu-first=m")), Ok(separate));
}

/// T8 (R-218 items 1 and 4): a separate value that starts with a dash is refused
/// as a missing value; the `=` form takes it.
#[test]
fn a_dash_leading_separate_mootai_value_is_refused() {
    for argv in ["--kind encoder --inputs /i --model -x", "--kind encoder --inputs /i --model --"] {
        let got = parse_bench_on(arguments(argv), false);
        assert!(got.is_err(), "bench {argv} must be refused as a missing value, got {got:?}");
    }
    let got = parse(arguments("serve --span-encoder -x"));
    assert!(got.is_err(), "serve --span-encoder -x must be refused as a missing value, got {got:?}");
    assert_eq!(parse_bench_on(arguments("--kind encoder --inputs /i --model=-x"), false).map(|options| options.model),
        Ok(PathBuf::from("-x")));
}

/// T9 (R-218 items 1 and 4): `--name=` reads as the bare `--name`; an empty
/// separate token and a lone dash are values.
#[test]
fn an_empty_mootai_equals_reads_as_the_bare_option() {
    assert_eq!(parse_bench_on(arguments("--kind encoder --inputs /i --model= /m"), false).map(|options| options.model),
        Ok(PathBuf::from("/m")));
    let at_end = parse_bench_on(arguments("--kind encoder --inputs /i --model="), false);
    assert!(at_end.is_err(), "--model= at the end of the line must be refused, got {at_end:?}");
    let dash = parse_bench_on(arguments("--kind encoder --inputs /i --model= -x"), false);
    assert!(dash.is_err(), "--model= -x must be refused as a missing value, got {dash:?}");
    assert_eq!(parse_bench_on(tokens(&["--kind", "encoder", "--inputs", "/i", "--model", ""]), false).map(|options| options.model),
        Ok(PathBuf::from("")));
    assert_eq!(parse_bench_on(tokens(&["--kind", "encoder", "--inputs", "/i", "--model", "-"]), false).map(|options| options.model),
        Ok(PathBuf::from("-")));
}
