// codechi:test rit
use aria_mcp::build_fact_extraction_cycle;
use aria_mcp::process_model_runtime::native_package_fixtures::write_tiny_package;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::fact_extraction_open_estate::open_estate;
use crate::scratch;
use scratch::ScratchDir;

#[test]
fn tiny_selected_without_a_mootai_child_builds_no_extraction_cycle() {
    // The mootai child OnceLock must be empty; every extraction builder and process-model route reads it.
    if crate::reexec::run_in_child() {
        return;
    }

    assert!(
        aria_mcp::process_model_runtime::mootai_child().is_none(),
        "this test binary must start with no mootai child installed"
    );

    let scratch = ScratchDir::new("aria-fec-no-mootai");
    let onnx_asset = scratch.join("tiny");
    write_tiny_package(&onnx_asset, 1_073_741_824);
    std::fs::write(
        scratch.join("config.json"),
        format!(
            r#"{{"fact_extraction":{{"onnx_asset":"{}","tokenizer":"{}","model_version":"test-v1"}}}}"#,
            onnx_asset.display(), onnx_asset.join("tokenizer.json").display()
        ),
    )
    .unwrap();

    let (coord, handle) = open_estate();
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtractor,
                EstatePreferenceValue::Nuextract,
                0,
            )
            .unwrap();
    }

    let cycle = build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None);
    assert!(
        cycle.is_none(),
        "the Tiny with no mootai child must build no extraction cycle; got Some(cycle)"
    );
}

fn dream_without_mootai(master: EstatePreferenceValue) -> Option<String> {
    const CHILD: &str = "ARIA_NO_MOOTAI_DREAM_TEST_CHILD";
    const BEGIN: &str = "--- dream calls stderr begin ---";
    const END: &str = "--- dream calls stderr end ---";
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    if std::env::var(CHILD).as_deref() != Ok(name) {
        let output = aria_mcp::build_serial::test_process::run_test_child(
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--nocapture", "--test-threads=1"])
                .env(CHILD, name),
        );
        let (_, rest) = output.split_once(BEGIN).expect("child started the calls");
        let (stderr, _) = rest.split_once(END).expect("child finished the calls");
        return Some(stderr.strip_prefix('\n').expect("begin marker ends with a newline").to_owned());
    }

    assert!(aria_mcp::process_model_runtime::mootai_child().is_none());
    let scratch = ScratchDir::new("aria-fec-no-mootai-dream");
    std::fs::write(scratch.join("config.json"), r#"{"daemon":{}}"#).unwrap();
    let (coord, handle) = open_estate();
    {
        let coord = coord.lock().unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, master, 0).unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtractor, EstatePreferenceValue::Nuextract, 0).unwrap();
    }
    eprintln!("{BEGIN}");
    assert!(aria_mcp::runtime::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None).is_none());
    assert!(aria_mcp::runtime::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None).is_none());
    eprintln!("{END}");
    None
}

#[test]
fn fact_extraction_without_mootai_is_silent_while_off() {
    if let Some(stderr) = dream_without_mootai(EstatePreferenceValue::Off) {
        assert!(stderr.is_empty(), "unexpected stderr while Off:\n{stderr}");
    }
}

#[test]
fn fact_extraction_without_mootai_notices_each_dream_run() {
    if let Some(stderr) = dream_without_mootai(EstatePreferenceValue::On) {
        assert!(!stderr.contains("registration matches cannot load"), "unexpected configure-time notice:\n{stderr}");
        assert_eq!(stderr.lines().count(), 2, "one notice per dream run:\n{stderr}");
        assert!(stderr.lines().all(|line| line.contains("the Tiny cannot load")
            && line.contains("no extractor is available, so signal 14 is inactive")),
            "unexpected notice:\n{stderr}");
    }
}
