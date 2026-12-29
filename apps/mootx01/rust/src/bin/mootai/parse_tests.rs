// codechi:test rit
use model_runtime_kit::ModelComputeUnit;

use super::parse;
use crate::default_threads::default_threads;
use crate::mootai_test_support::arguments;
use crate::options::Options;

#[test]
fn the_options_parse_as_swift_names_them() {
    let parsed = parse(arguments("serve --span-encoder /a --minilm-span-encoder /c --pair-scorer /b \
        --gpu-first m --gpu-first n --threads 6 -- --gguf g")).unwrap();
    assert_eq!(parsed, Options { span_encoder: Some("/a".into()), minilm_span_encoder: Some("/c".into()),
        pair_scorer: Some("/b".into()),
        gpu_first: vec!["m".into(), "n".into()], start_unit: None, threads: Some(6), nuextract: arguments("--gguf g") });
    assert_eq!(parse(vec![]).unwrap(), Options::default());
    assert!(parse(arguments("--bogus")).is_err() && parse(arguments("--threads")).is_err());
    assert!(default_threads() >= 1);
    let start_unit_rows: [(&str, Result<Option<ModelComputeUnit>, ()>); 5] = [
        ("serve --start-unit gpu", Ok(Some(ModelComputeUnit::Gpu))),
        ("--start-unit=cpu", Ok(Some(ModelComputeUnit::Cpu))),
        ("serve", Ok(None)),
        ("--start-unit neural-engine", Err(())),
        ("--start-unit bogus", Err(())),
    ];
    for (input, expected) in start_unit_rows {
        assert_eq!(parse(arguments(input)).map(|options| options.start_unit).map_err(|_| ()), expected, "{input}");
    }
}
