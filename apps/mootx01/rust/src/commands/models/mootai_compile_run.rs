use std::io::{stdout, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use model_runtime_kit::ModelComputeUnit;

use super::{ready_npu_providers, CompilePackage, CompileReport};

pub fn mootai_compile_run(executable: std::io::Result<PathBuf>) -> CompilePackage {
    let mootai = executable.map(|executable| moot_product_identity::installed_share::mootai_executable(&executable))
        .map_err(|error| error.to_string());
    Box::new(move |directory, selector, units| {
        ready_npu_providers();
        let mut kept = String::new();
        let exit = mootai.clone().and_then(|mootai| run(&mootai, directory, selector, units, &mut kept)
            .map_err(|error| error.to_string()));
        CompileReport::new(directory, &kept, exit, units)
    })
}

fn run(mootai: &Path, directory: &Path, selector: Option<&Path>, units: &[ModelComputeUnit], kept: &mut String)
    -> std::io::Result<ExitStatus> {
    let mut command = Command::new(mootai);
    command.arg("compile").arg(directory);
    if units != ModelComputeUnit::ALL.as_slice() {
        for unit in units { command.arg("--unit").arg(unit.as_str()); }
    }
    if let Some(selector) = selector { command.arg("--selector").arg(selector); }
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).spawn()?;
    if let Some(output) = child.stdout.take() {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if line.starts_with("compiling ") {
                let mut out = stdout().lock();
                let _ = writeln!(out, "{line}");
                let _ = out.flush();
            } else {
                kept.push_str(&line);
                kept.push('\n');
            }
        }
    }
    child.wait()
}
