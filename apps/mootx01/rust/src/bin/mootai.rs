//! `mootai`, the model worker program (MODELRUNTIMEKIT_SPEC § The model worker
//! program): arguments, the protocol-6 pipe loop, and nothing else. The models,
//! slots, load states and placement rules are model-runtime-kit's `ModelHost`;
//! the kits that own the models supply its loaders; model-runtime-kit's
//! `mootai_wire` translates the frames, and extraction is FactExtractionKit's
//! `tiny_extraction_operation`, registered on the host. mootx01 starts it as
//! its model child, `mootai serve`, through
//! `aria_mcp::runtime::configure_mootai_child_from_settings`. Before it builds
//! its host, `serve` records the ONNX Runtime library path from the product
//! configuration directory (`record_onnx_runtime_then_serve`).

use std::io::{stdin, stdout, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use model_runtime_kit::mootai_wire;
use model_runtime_kit::protocol::{read_frame_or_eof, write_frame, WorkerRequest, WorkerResponse};
use model_runtime_kit::ModelHost;

#[path = "mootai/record_onnx_runtime_then_serve.rs"] mod record_onnx_runtime_then_serve;
use record_onnx_runtime_then_serve::record_onnx_runtime_then_serve;
#[path = "mootai/register_product_backends.rs"] mod register_product_backends;
#[path = "mootai/bench.rs"] mod bench;
use bench::bench;
#[path = "mootai/bench_constants.rs"] mod bench_constants;
#[path = "mootai/bench_flag_takes_value.rs"] mod bench_flag_takes_value;
#[path = "mootai/bench_options.rs"] mod bench_options;
#[path = "mootai/classification.rs"] mod classification;
#[path = "mootai/compile.rs"] mod compile;
use compile::compile;
#[path = "mootai/compile_descriptors.rs"] mod compile_descriptors;
#[path = "mootai/compile_encoder.rs"] mod compile_encoder;
#[path = "mootai/compile_line.rs"] mod compile_line;
#[path = "mootai/compile_options.rs"] mod compile_options;
#[path = "mootai/count_sample.rs"] mod count_sample;
#[path = "mootai/default_threads.rs"] mod default_threads;
#[path = "mootai/host.rs"] mod host;
use host::host;
#[path = "mootai/loaders.rs"] mod loaders;
#[path = "mootai/option_value.rs"] mod option_value;
#[path = "mootai/options.rs"] mod options;
#[path = "mootai/parse.rs"] mod parse;
use parse::parse;
#[path = "mootai/parse_bench.rs"] mod parse_bench;
use parse_bench::parse_bench;
#[path = "mootai/parse_compile.rs"] mod parse_compile;
use parse_compile::parse_compile;
#[path = "mootai/parse_bench_on.rs"] mod parse_bench_on;
#[path = "mootai/peak_resident_bytes.rs"] mod peak_resident_bytes;
#[path = "mootai/sampler.rs"] mod sampler;
#[path = "mootai/sampler_impl.rs"] mod sampler_impl;
#[path = "mootai/stress.rs"] mod stress;
#[path = "mootai/stress_arguments.rs"] mod stress_arguments;
#[path = "mootai/stress_drop.rs"] mod stress_drop;
#[cfg(windows)]
#[path = "mootai/windows_process.rs"] mod windows_process;
#[path = "mootai/workload.rs"] mod workload;
#[path = "mootai/workload_impl.rs"] mod workload_impl;

const USAGE: &str = "usage: mootai [serve] [--span-encoder <dir>] [--minilm-span-encoder <dir>] [--pair-scorer <dir>] \
[--gpu-first <model>]... \
[--start-unit gpu|cpu] [--threads <n>] [-- <nuextract engine options>]\n       \
mootai bench --kind encoder|pair|classifier|nuextract --inputs <file> [--model <dir or descriptor>] [--repeat <n>] \
[--stress] [--gpu-first <model>]... [--threads <n>] [-- <nuextract engine options>]\n       \
mootai compile <package-dir>... [--unit neural-engine|gpu|cpu]... [--selector <finder-dir>]";

/// The longest the unload at the end of `serve` waits for hosted models to unload,
/// including a load still in flight that the unload discards. The parent
/// (model-runtime-kit's MootAIChild, `GRACEFUL_EXIT` in model-runtime-kit's mootai_child)
/// stops this process after stdin EOF with a 5 s graceful exit before SIGKILL, so
/// 3 s keeps the unload wait inside that window; a longer wait could be killed
/// mid-unload. It bounds the unload wait only: `host.lanes.finish()`, which runs
/// before it, is not bounded.
const UNLOAD_BOUND: Duration = Duration::from_secs(3);

/// The pipe loop: a frame in; its answer on its chip's lane, or at once when it
/// takes no slot or its chip has none free; every answer written whole, with
/// the slots and load states, as its lane finishes it.
fn serve<W: Write + Send + 'static>(host: Arc<ModelHost>, mut input: impl Read, output: Arc<Mutex<W>>) -> Result<(), String> {
    let send = {
        let (host, output) = (Arc::clone(&host), Arc::clone(&output));
        move |response: WorkerResponse| {
            let framed = mootai_wire::decorate(response, &host);
            // A write that fails means the daemon has gone; the read loop then ends.
            let _ = write_frame(&mut *output.lock().unwrap_or_else(|p| p.into_inner()), &framed);
        }
    };
    while let Some(request) = read_frame_or_eof::<WorkerRequest>(&mut input)? {
        let Some(unit) = mootai_wire::unit_for(&request, &host) else {
            send(mootai_wire::answer(&request, &host));
            continue;
        };
        let (worker, deliver) = (Arc::clone(&host), send.clone());
        let pending = request.clone();
        let accepted = host.lanes.submit(unit, move || mootai_wire::answer(&pending, &worker), deliver);
        if !accepted { send(mootai_wire::no_slot(&request, unit)); }
    }
    host.lanes.finish();
    // The loads this abandons at the bound are dropped: their ids are not
    // reported, because the process exits next.
    let _ = host.unload_all_within(UNLOAD_BOUND);
    Ok(())
}

fn main() {
    onnx_runtime_lib::disable_telemetry_at_program_start();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().map(String::as_str) == Some("bench") {
        let outcome = parse_bench(arguments[1..].to_vec()).map_err(|error| (64, format!("{error}\n{USAGE}")))
            .and_then(bench);
        if let Err((code, error)) = outcome {
            eprintln!("mootai: {error}");
            std::process::exit(code);
        }
        return;
    }
    if arguments.first().map(String::as_str) == Some("compile") {
        let options = parse_compile(arguments[1..].to_vec()).unwrap_or_else(|error| {
            eprintln!("mootai: {error}\n{USAGE}");
            std::process::exit(64);
        });
        record_onnx_runtime_then_serve(aria_mcp::runtime::configure_onnx_runtime_from_settings, || compile(&options));
        return;
    }
    let options = match parse(arguments) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("mootai: {error}\n{USAGE}");
            std::process::exit(64);
        }
    };
    record_onnx_runtime_then_serve(aria_mcp::runtime::configure_onnx_runtime_from_settings, || {
        if let Err(error) = serve(Arc::new(host(&options)), stdin().lock(), Arc::new(Mutex::new(stdout()))) {
            eprintln!("mootai: {error}");
            std::process::exit(1);
        }
    });
}

#[cfg(test)]
#[path = "mootai/serve_host_tests.rs"]
mod serve_host_tests;

#[cfg(test)]
#[path = "mootai/serve_tests.rs"]
mod serve_tests;

#[cfg(test)]
#[path = "mootai/mootai_test_support.rs"]
mod mootai_test_support;
