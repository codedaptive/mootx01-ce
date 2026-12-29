use crate::env_path::env_path;
use crate::onnx_tiny_reference::{package_or_skip, prefill_tokens, references, sequences};
use fact_extraction_kit_providers::test_support::onnx_tiny_teacher_forced_logits;

const PEAK_CHILD: &str = "MOOT_ONNX_TINY_PEAK_CHILD";
const CHILD_LINE: &str = "onnx-tiny-peak-child footprint_bytes=";
const PACKAGE_FILES: [&str; 6] = ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data",
    "tokenizer.json", "export-receipt.json"];

#[test]
fn onnx_tiny_peak_of_three_fresh_runs() {
    let Some(package) = package_or_skip() else { return };
    let runs: Vec<u64> = (0..3).map(|_| child_peak()).collect();
    assert!(runs.iter().all(|&run| run > 0), "a run measured no footprint: {runs:?}");
    let installed: u64 = PACKAGE_FILES.iter().map(|file| std::fs::metadata(package.join(file)).unwrap().len()).sum();
    let measured = runs.iter().copied().max().unwrap_or(0).max(installed);
    println!("onnx-tiny-peak runs={},{},{} installed_bytes={installed} measured_peak_bytes={measured}",
        runs[0], runs[1], runs[2]);
}

fn child_peak() -> u64 {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "onnx_tiny_live_peak::onnx_tiny_peak_child", "--nocapture", "--test-threads=1"])
        .env(PEAK_CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "peak child failed: {stdout}{}", String::from_utf8_lossy(&output.stderr));
    footprint_from_stdout(&stdout).unwrap_or_else(|| panic!("peak child printed no footprint: {stdout}"))
}

fn footprint_from_stdout(stdout: &str) -> Option<u64> {
    stdout.lines().find_map(|line| {
        let (_, value) = line.split_once(CHILD_LINE)?;
        value.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
    })
}

#[test]
fn footprint_from_stdout_finds_marker_anywhere_in_line() {
    let rows = [
        ("test onnx_tiny_live_peak::onnx_tiny_peak_child ... onnx-tiny-peak-child footprint_bytes=123456\n", Some(123456)),
        ("onnx-tiny-peak-child footprint_bytes=123456\n", Some(123456)),
        ("running 1 test\ntest onnx_tiny_live_peak::onnx_tiny_peak_child ... ok\n", None),
    ];
    for (input, expected) in rows {
        assert_eq!(footprint_from_stdout(input), expected, "input: {input:?}");
    }
}

#[test]
fn onnx_tiny_peak_child() {
    if std::env::var_os(PEAK_CHILD).is_none() {
        return;
    }
    let package = env_path("MOOT_NUEXTRACT_ONNX_TINY").unwrap();
    let references = references(&package);
    onnx_tiny_teacher_forced_logits(&package, prefill_tokens(&package), &sequences(&references), |_, _| {}).unwrap();
    println!("{CHILD_LINE}{}", lifetime_peak_footprint());
}

#[cfg(target_os = "macos")]
fn lifetime_peak_footprint() -> u64 {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SAFETY: proc_pid_rusage writes at most one rusage_info_v4 for RUSAGE_INFO_V4 into the buffer it is given.
    let status = unsafe { libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, info.as_mut_ptr().cast()) };
    assert_eq!(status, 0, "proc_pid_rusage");
    // SAFETY: the call returned 0, so it filled the zeroed buffer.
    unsafe { info.assume_init() }.ri_lifetime_max_phys_footprint
}

#[cfg(not(target_os = "macos"))]
fn lifetime_peak_footprint() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: getrusage writes one rusage into the buffer it is given.
    let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
    assert_eq!(status, 0, "getrusage");
    // SAFETY: the call returned 0, so it filled the zeroed buffer.
    u64::try_from(unsafe { usage.assume_init() }.ru_maxrss).unwrap() * 1024
}
