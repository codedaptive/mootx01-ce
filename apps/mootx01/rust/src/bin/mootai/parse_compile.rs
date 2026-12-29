use std::path::PathBuf;

use model_runtime_kit::ModelComputeUnit;

use super::compile_options::CompileOptions;
use super::option_value::option_value;

pub(super) fn parse_compile(arguments: Vec<String>) -> Result<CompileOptions, String> {
    let (mut packages, mut units, mut selector) = (Vec::new(), Vec::new(), None);
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        if !argument.starts_with('-') {
            packages.push(PathBuf::from(argument));
            continue;
        }
        let (name, attached) = argument.split_once('=').map_or((argument.as_str(), None), |(name, value)| (name, Some(value)));
        match name {
            "--unit" => {
                let value = option_value(name, attached, &mut arguments)?;
                let unit = ModelComputeUnit::named(&value)
                    .ok_or_else(|| format!("unknown unit {value:?}: use neural-engine, gpu or cpu"))?;
                if !units.contains(&unit) { units.push(unit); }
            }
            "--selector" => selector = Some(PathBuf::from(option_value(name, attached, &mut arguments)?)),
            _ => return Err(format!("unknown argument {argument:?}")),
        }
    }
    if packages.is_empty() { return Err("compile needs at least one package directory".into()); }
    if units.is_empty() { units = ModelComputeUnit::ALL.to_vec(); }
    Ok(CompileOptions { packages, units, selector })
}

#[cfg(test)]
#[path = "parse_compile_tests.rs"]
mod tests;
