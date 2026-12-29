// codechi:test rit
//! Early returns report an unavailable extractor when fact extraction is on.

use std::process::Command;
use std::sync::Arc;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::scratch::ScratchDir;

#[derive(Clone, Copy)]
enum Case {
    Poisoned,
    Unreadable,
    Rejected(EstatePreferenceValue),
}

#[test]
fn fact_extraction_early_return_notice() {
    let cases = [
        ("poisoned coordinator lock", Case::Poisoned, 1, 0),
        ("fact_extractor preference unreadable", Case::Unreadable, 1, 0),
        ("preferred worker rejected, master On", Case::Rejected(EstatePreferenceValue::On), 1, 1),
        ("preferred worker rejected, master Off", Case::Rejected(EstatePreferenceValue::Off), 0, 1),
    ];
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    const CHILD: &str = "ARIA_FACT_EARLY_RETURN_NOTICE_CHILD";
    if std::env::var(CHILD).as_deref() != Ok(name) {
        let output = aria_mcp::build_serial::test_process::run_test_child(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--nocapture", "--test-threads=1"])
                .env(CHILD, name),
        );
        let mut mismatches = Vec::new();
        for (row, _, expected_notices, expected_rejections) in cases {
            let begin = format!("--- BEGIN {row} ---");
            let end = format!("--- END {row} ---");
            let (_, rest) = output.split_once(&begin).unwrap_or_else(|| panic!("{row}: missing begin"));
            let (stderr, _) = rest.split_once(&end).unwrap_or_else(|| panic!("{row}: missing end"));
            let notices = stderr.lines().filter(|line| line.contains(
                "no extractor is available, so signal 14 is inactive")).count();
            let rejections = stderr.lines().filter(|line| line.contains(
                "mootx01: preferred worker configuration rejected:")).count();
            let passed = notices == expected_notices && rejections == expected_rejections;
            eprintln!("{row}: {} notice count {notices}/{expected_notices}, rejection count {rejections}/{expected_rejections}",
                if passed { "PASS" } else { "FAIL" });
            if !passed {
                mismatches.push(format!("{row}: notice {notices}/{expected_notices}, rejection {rejections}/{expected_rejections}"));
            }
        }
        assert!(mismatches.is_empty(), "count mismatches: {}", mismatches.join("; "));
        return;
    }

    for (row, case, _, _) in cases {
        let scratch = ScratchDir::new("aria-fact-early-return-notice");
        std::fs::write(scratch.join("config.json"), r#"{"daemon":{}}"#).unwrap();
        let registry = EstateRegistry::new_inmemory();
        let (coord, mut handle) = (registry.coord, registry.default.handle);
        match case {
            Case::Poisoned => {
                let coord = Arc::clone(&coord);
                std::thread::spawn(move || {
                    let _guard = coord.lock().unwrap();
                    panic!("poison coordinator for test");
                }).join().unwrap_err();
            }
            Case::Unreadable => {
                handle = EstateRegistry::new_inmemory().default.handle;
            }
            Case::Rejected(value) => {
                coord.lock().unwrap().provision_preference(
                    &handle, EstatePreferenceKey::FactExtraction, value, 0,
                ).unwrap();
                std::fs::write(scratch.join("qualified-workers.json"), "not json").unwrap();
            }
        }
        eprintln!("--- BEGIN {row} ---");
        assert!(aria_mcp::build_fact_extraction_cycle(&coord, handle, Some(scratch.path()), None).is_none(),
            "{row}: build returned a cycle");
        eprintln!("--- END {row} ---");
    }
}
