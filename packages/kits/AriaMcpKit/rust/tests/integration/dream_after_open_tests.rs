// codechi:test rit
use std::cell::{Cell, RefCell};

use aria_mcp::dream_runner::{
    run_one_dreaming_cycle_with_after_open, set_dream_hlc_for_testing, take_dream_steps_for_testing,
    DreamRunError,
};
use aria_mcp::estate_registry::EstateOpening;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::open_filed_estate;
use crate::scratch::ScratchDir;

#[test]
fn dream_after_open_hook() {
    let mut failed = Vec::new();
    for name in ["success", "hook error", "absent", "non-estate"] {
        if std::panic::catch_unwind(|| {
            let dir = match name {
                "success" | "hook error" => {
                    let (dir, registry) = open_filed_estate();
                    drop(registry);
                    dir
                }
                _ => ScratchDir::new("dream-after-open"),
            };
            let path = dir.join("estate.sqlite");
            if name == "non-estate" {
                std::fs::write(&path, b"not an estate").unwrap();
            }
            if name == "success" || name == "hook error" {
                set_dream_hlc_for_testing(HLCGenerator::new(1));
            }
            take_dream_steps_for_testing();
            let calls = Cell::new(0);
            let steps_at_hook = RefCell::new(Vec::new());
            let result = run_one_dreaming_cycle_with_after_open(
                &path.to_string_lossy(), "dream-duty-refusal", EstateOpening::TRANSIENT,
                persistence_kit::EstateEncryptionConfig::plaintext(),
                1_800_000_000.0, "0f1e2d3c-4b5a-4697-8877-665544332211", || {
                    calls.set(calls.get() + 1);
                    *steps_at_hook.borrow_mut() = take_dream_steps_for_testing();
                    if name == "hook error" { Err("refresh failed".into()) } else { Ok(()) }
                },
            );
            let mut steps = steps_at_hook.into_inner();
            if calls.get() == 1 {
                assert_eq!(steps, ["after open"], "{name}: steps at hook");
            }
            steps.extend(take_dream_steps_for_testing());
            match name {
                "success" => {
                    assert!(result.is_ok(), "{name}: {result:?}");
                    assert_eq!(calls.get(), 1, "{name}: calls");
                    assert!(steps.starts_with(&["after open", "dreaming cycle"]), "{name}: {steps:?}");
                    assert_eq!(steps.iter().filter(|step| **step == "after open").count(), 1, "{name}: steps");
                }
                "hook error" => {
                    assert_eq!(result.map(|_| ()), Err(DreamRunError::AfterOpen("refresh failed".into())), "{name}: result");
                    assert_eq!(calls.get(), 1, "{name}: calls");
                    assert_eq!(steps, ["after open"], "{name}: steps");
                }
                "absent" => {
                    assert!(!result.unwrap().cycle_ran, "{name}: cycle ran");
                    assert_eq!(calls.get(), 0, "{name}: calls");
                    assert!(steps.is_empty(), "{name}: {steps:?}");
                }
                "non-estate" => {
                    assert!(matches!(result, Err(DreamRunError::EstateOpen(_))), "{name}: {result:?}");
                    assert_eq!(calls.get(), 0, "{name}: calls");
                    assert!(steps.is_empty(), "{name}: {steps:?}");
                }
                _ => unreachable!(),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
