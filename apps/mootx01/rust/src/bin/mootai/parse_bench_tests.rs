// codechi:test zit
use super::parse_bench;
use crate::bench_options::BenchOptions;
use crate::classification::classification;
use crate::mootai_test_support::arguments;

#[test]
fn the_bench_options_parse_as_swift_names_them() {
    let parsed = parse_bench(arguments("--model /m --kind pair --inputs /i --repeat 3 --stress --gpu-first m -- --gguf g")).unwrap();
    assert_eq!(parsed, BenchOptions { model: "/m".into(), kind: "pair".into(), inputs: "/i".into(), repeats: 3, stress: true,
        parent: None, gpu_first: vec!["m".into()], nuextract: arguments("--gguf g"), ..Default::default() });
    assert!(parse_bench(arguments("--kind encoder")).is_err() && parse_bench(arguments("--bogus x")).is_err());
    let request = classification(r#"{"text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"r","limit":2}"#).unwrap();
    assert_eq!((request.labels.len(), request.multi_label, request.limit), (1, true, 2));
    assert!(classification(r#"{"labels":[]}"#).is_err());
    assert!(classification(r#"{"text":"t","labels":[],"taskRecipe":"r","limit":1}"#).is_err(), "multiLabel is required, as in Swift");
}
