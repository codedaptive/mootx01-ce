//! `bench`: `mootai bench`, with `run_bench`, the helper only it uses.

use model_runtime_kit::{model_bench, process_policy, ModelHost};

use super::bench_constants::{SAMPLED_ITEM_SECONDS, STRESS_HEAD_START_SECONDS};
use super::bench_options::BenchOptions;
use super::default_threads::default_threads;
use super::peak_resident_bytes::peak_resident_bytes;
use super::sampler::Sampler;
use super::stress::Stress;
use super::stress_arguments::stress_arguments;
#[cfg(windows)]
use super::windows_process;
use super::workload::Workload;

/// `mootai bench`: a fixed workload on one model in this process
/// (model-runtime-kit `model_bench`), printed as one JSON object with the
/// process's peak memory, a stack sample taken while the items ran, and, under
/// `--stress`, a second process holding the Neural Engine.
/// Exits 64 (a usage error) for inputs that do
/// not parse, 1 for any later failure.
pub(super) fn bench(options: BenchOptions) -> Result<(), (i32, String)> {
    let text = std::fs::read_to_string(&options.inputs).map_err(|e| (1, format!("{}: {e}", options.inputs.display())))?;
    let lines: Vec<String> = text.lines().filter(|line| !line.is_empty()).map(String::from).collect();
    if lines.is_empty() { return Err((64, "--inputs has no line".into())); }
    let workload = Workload::parse(&options, lines).map_err(|error| (64, error))?;
    run_bench(&options, &workload).map_err(|error| (1, error))
}

/// Runs the bench or holds its model. On Windows an absent, inaccessible,
/// unqueryable, or reused parent pid ends the holder successfully.
fn run_bench(options: &BenchOptions, workload: &Workload) -> Result<(), String> {
    let options = options.clone();
    ModelHost::adopt_process_rules(options.gpu_first.iter().cloned());
    process_policy::set_onnx_intra_op_threads(options.threads.unwrap_or_else(default_threads));
    let host = workload.host(&options);
    if options.hold {
        // The holder keeps one host loaded until its parent is gone or the bench kills it.
        #[cfg(unix)]
        // SAFETY: getppid has no preconditions.
        let parent = unsafe { libc::getppid() };
        #[cfg(unix)]
        let parent_is_alive = || {
            // SAFETY: getppid has no preconditions.
            unsafe { libc::getppid() == parent }
        };
        #[cfg(windows)]
        let Some(parent) = windows_process::Parent::open(options.parent) else { return Ok(()); };
        #[cfg(windows)]
        let parent_is_alive = || !parent.has_exited();
        #[cfg(not(any(unix, windows)))]
        let parent_is_alive = || false;
        while parent_is_alive() {
            let pass = workload.run(&host, &options, model_bench::BenchPlan::repeats(1), &mut || {});
            // A model that is waiting or off fails at once; pause rather than spin.
            if pass.load_seconds.is_none() { std::thread::sleep(std::time::Duration::from_secs(1)); }
        }
        return Ok(());
    }
    let stress = if options.stress {
        let arguments = stress_arguments(&std::env::args().skip(1).collect::<Vec<_>>(), cfg!(windows).then(std::process::id));
        let child = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?).args(arguments)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map_err(|e| e.to_string())?;
        let stress = Stress(child);
        std::thread::sleep(std::time::Duration::from_secs(STRESS_HEAD_START_SECONDS));
        Some(stress)
    } else { None };
    let mut sampler = None;
    let plan = model_bench::BenchPlan { repeats: options.repeats, minimum_seconds: SAMPLED_ITEM_SECONDS };
    let mut report = workload.run(&host, &options, plan, &mut || sampler = Some(Sampler::start()));
    report.stress_process = stress.as_ref().map(|stress| stress.0.id());
    drop(stress);
    report.stack_sample = sampler.and_then(Sampler::finish);
    report.peak_resident_bytes = peak_resident_bytes();
    println!("{}", serde_json::to_string(&report).map_err(|e| e.to_string())?);
    Ok(())
}
