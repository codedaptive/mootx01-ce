use std::path::PathBuf;

use model_runtime_kit::ModelComputeUnit;

use super::option_value::option_value;
use super::options::Options;

pub(super) fn parse(arguments: Vec<String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut arguments = arguments.into_iter().peekable();
    if arguments.peek().map(String::as_str) == Some("serve") { arguments.next(); }
    while let Some(flag) = arguments.next() {
        if flag == "--" { options.nuextract = arguments.collect(); break; }
        let (name, attached) = flag.split_once('=').map_or((flag.as_str(), None), |(name, value)| (name, Some(value)));
        let mut value = || option_value(name, attached, &mut arguments);
        match name {
            "--span-encoder" => options.span_encoder = Some(PathBuf::from(value()?)),
            "--minilm-span-encoder" => options.minilm_span_encoder = Some(PathBuf::from(value()?)),
            "--pair-scorer" => options.pair_scorer = Some(PathBuf::from(value()?)),
            "--gpu-first" => options.gpu_first.push(value()?),
            "--start-unit" => options.start_unit = Some(ModelComputeUnit::named(&value()?).filter(|unit| *unit != ModelComputeUnit::NeuralEngine)
                .ok_or_else(|| "--start-unit takes gpu or cpu".to_string())?),
            "--threads" => options.threads = Some(value()?.parse().map_err(|_| "--threads takes a count".to_string())?),
            _ => return Err(format!("unknown argument {flag:?}")),
        }
    }
    Ok(options)
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
