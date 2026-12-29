// codechi:test rit
use std::path::PathBuf;

use model_runtime_kit::ModelComputeUnit::{Cpu, Gpu, NeuralEngine};

use super::parse_compile;
use crate::compile_options::CompileOptions;
use crate::mootai_test_support::arguments;

#[test]
fn compile_arguments_parse_per_the_contract() {
    let options = |packages: &[&str], units, selector: Option<&str>| Ok::<_, String>(CompileOptions {
        packages: packages.iter().map(PathBuf::from).collect(), units, selector: selector.map(PathBuf::from) });
    let rows = [
        ("/p", options(&["/p"], vec![NeuralEngine, Gpu, Cpu], None)),
        ("/p /q --unit cpu", options(&["/p", "/q"], vec![Cpu], None)),
        ("--unit gpu /p --unit=neural-engine --unit gpu", options(&["/p"], vec![Gpu, NeuralEngine], None)),
        ("/j --selector /f", options(&["/j"], vec![NeuralEngine, Gpu, Cpu], Some("/f"))),
        ("/j --selector=/f --unit cpu", options(&["/j"], vec![Cpu], Some("/f"))),
    ];
    for (line, expected) in rows {
        assert_eq!(parse_compile(arguments(line)), expected, "{line}");
    }
    for bad in ["", "--unit cpu", "/p --unit tpu", "/p --unit", "/p --selector", "/p --bogus", "/p -x"] {
        assert!(parse_compile(arguments(bad)).is_err(), "{bad:?}");
    }
}
