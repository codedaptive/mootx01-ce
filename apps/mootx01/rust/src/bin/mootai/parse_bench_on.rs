//! `parse_bench_on`: the bench flag parser, with the Windows-only `--parent`
//! as a parameter.

use std::path::PathBuf;

use super::bench_flag_takes_value::bench_flag_takes_value;
use super::bench_options::BenchOptions;
use super::option_value::option_value;

/// Parses bench flags, accepting `--parent` only for a Windows holder.
pub(super) fn parse_bench_on(arguments: Vec<String>, windows: bool) -> Result<BenchOptions, String> {
    let mut options = BenchOptions { repeats: 1, ..Default::default() };
    let mut arguments = arguments.into_iter();
    while let Some(flag) = arguments.next() {
        if flag == "--" { options.nuextract = arguments.collect(); break; }
        let (name, attached) = flag.split_once('=').map_or((flag.as_str(), None), |(name, value)| (name, Some(value)));
        let mut value = || option_value(name, attached, &mut arguments);
        match name {
            _ if !bench_flag_takes_value(name) && attached.unwrap_or("").is_empty() => {
                options.stress |= name == "--stress";
                options.hold |= name == "--hold";
            }
            "--model" => options.model = PathBuf::from(value()?),
            "--kind" => options.kind = value()?,
            "--inputs" => options.inputs = PathBuf::from(value()?),
            "--repeat" => options.repeats = value()?.parse().map_err(|_| "--repeat takes a count".to_string())?,
            "--gpu-first" => options.gpu_first.push(value()?),
            "--threads" => options.threads = Some(value()?.parse().map_err(|_| "--threads takes a count".to_string())?),
            "--parent" => {
                let value = value()?;
                if !windows { return Err("--parent is Windows-only".into()); }
                options.parent = Some(value.parse().map_err(|_| "--parent takes a process id (u32)".to_string())?);
            }
            _ => return Err(format!("unknown argument {flag:?}")),
        }
    }
    if options.parent.is_some() && !options.hold { return Err("--parent requires --hold".into()); }
    if options.kind.is_empty() || options.inputs.as_os_str().is_empty() { return Err("bench takes --kind and --inputs".into()); }
    Ok(options)
}

#[cfg(test)]
#[path = "parse_bench_on_tests.rs"]
mod tests;
