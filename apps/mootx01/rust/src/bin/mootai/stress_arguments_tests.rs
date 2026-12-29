// codechi:test zit
use super::stress_arguments;
use crate::mootai_test_support::arguments;
use crate::parse_bench_on::parse_bench_on;
use std::path::PathBuf;

#[test]
fn the_windows_stress_child_gets_the_bench_parent_pid() {
    assert_eq!(stress_arguments(&arguments("bench --kind encoder --gpu-first m --stress --repeat 2 --gpu-first n"), Some(4242)),
        arguments("bench --kind encoder --hold --repeat 2 --parent 4242"));
    let forwarded = stress_arguments(&arguments("bench --kind extractor --inputs /i --stress -- --gguf /m"), Some(4242));
    assert_eq!(forwarded, arguments("bench --kind extractor --inputs /i --hold --parent 4242 -- --gguf /m"));
    let parsed = parse_bench_on(forwarded[1..].to_vec(), true).unwrap();
    assert_eq!(parsed.parent, Some(4242));
    assert_eq!(parsed.nuextract, arguments("--gguf /m"));
}

#[test]
fn the_stress_child_distinguishes_flag_positions_from_values() {
    let forwarded = stress_arguments(&arguments("bench --kind extractor --inputs /i --model=-- --stress -- --gguf /m"), Some(4242));
    assert_eq!(forwarded, arguments("bench --kind extractor --inputs /i --model=-- --hold --parent 4242 -- --gguf /m"));
    let parsed = parse_bench_on(forwarded[1..].to_vec(), true).unwrap();
    assert_eq!(parsed.model, PathBuf::from("--"));
    assert_eq!(parsed.parent, Some(4242));
    assert!(parsed.hold);
    assert_eq!(parsed.nuextract, arguments("--gguf /m"));

    for (original, expected) in [
        ("bench --kind extractor --inputs /i --model --stress --stress",
            "bench --kind extractor --inputs /i --model --stress --hold"),
        ("bench --kind extractor --inputs /i --model --gpu-first --stress",
            "bench --kind extractor --inputs /i --model --gpu-first --hold"),
        ("bench --kind extractor --inputs /i --gpu-first -- --stress",
            "bench --kind extractor --inputs /i --hold"),
        ("bench --kind extractor --inputs /i --hold -- --stress --gpu-first worker --hold",
            "bench --kind extractor --inputs /i --hold -- --stress --gpu-first worker --hold"),
        ("bench --kind extractor --inputs /i --model --gpu-first=x --gpu-first=y --stress",
            "bench --kind extractor --inputs /i --model --gpu-first=x --hold"),
    ] {
        assert_eq!(stress_arguments(&arguments(original), None), arguments(expected), "{original}");
    }
}

#[test]
fn the_stress_rewrite_parses_as_the_hold_of_the_same_bench() {
    for flags in [
        "--model=--stress --stress",
        "--model=--gpu-first --stress",
        "--gpu-first=-- --stress",
        "--stress --hold -- --stress --gpu-first worker --hold",
        "--model=--gpu-first=x --gpu-first=y --stress",
        "--model=-- --stress -- --gguf /m",
        "--stress=",
        "--model= /m --stress",
        "--gpu-first= g --stress",
        "--model= /m --gpu-first g --stress",
        "--stress --gpu-first=g",
    ] {
        let argv = arguments(&format!("bench --kind extractor --inputs /i {flags}"));
        let original = parse_bench_on(argv[1..].to_vec(), false);
        assert!(original.is_ok(), "{flags}: {original:?}");
        let original = original.unwrap();
        assert!(original.stress, "{flags}");
        let rewritten = stress_arguments(&argv, None);
        let child = parse_bench_on(rewritten[1..].to_vec(), false)
            .unwrap_or_else(|error| panic!("{flags}: rewritten {rewritten:?}: {error}"));
        assert!(child.hold, "{flags}");
        assert!(!child.stress, "{flags}");
        assert!(child.gpu_first.is_empty(), "{flags}");
        assert_eq!(child.model, original.model, "{flags}");
        assert_eq!(child.kind, original.kind, "{flags}");
        assert_eq!(child.inputs, original.inputs, "{flags}");
        assert_eq!(child.repeats, original.repeats, "{flags}");
        assert_eq!(child.threads, original.threads, "{flags}");
        assert_eq!(child.nuextract, original.nuextract, "{flags}");
    }
}
