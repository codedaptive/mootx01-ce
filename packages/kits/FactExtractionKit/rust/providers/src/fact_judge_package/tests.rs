// codechi:test rit
use super::lazy_fact_judge::LazyFactJudge;
use super::load_judge::LoadJudge;
use super::model_files::load_failure_is_invalid;
use super::support::invalid;
use super::verified_before_load::verified_before_load;
use crate::kept_load::KeptLoad;
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactSourceAccess};
use model_runtime_kit::WalkFailure;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn receipt_hash_hashes_only_a_pinned_regular_receipt_within_the_maximum() {
    use model_runtime_kit::export_receipt::MAXIMUM_BYTES;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("export-receipt.json");
    let maximum = vec![b' '; usize::try_from(MAXIMUM_BYTES).unwrap()];
    let oversized = vec![b' '; usize::try_from(MAXIMUM_BYTES + 1).unwrap()];
    let rows: [(&str, &[u8], bool, bool, Option<&str>); 5] = [
        ("pinned stat failure", b"abc", true, true, None),
        ("pinned regular file", b"abc", true, false, Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")),
        ("unpinned regular file", b"abc", false, false, None),
        ("pinned regular file of maximum+1 bytes", &oversized, true, false, None),
        ("pinned regular file of exactly maximum bytes", &maximum, true, false, Some("0beca823b527427c6f6abccba22309ee6137100421b0037578e4521d5f2b7302")),
    ];
    for (case, bytes, pinned, denied, expected) in rows {
        std::fs::write(&path, bytes).unwrap();
        let metadata = if denied {
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        } else {
            std::fs::symlink_metadata(&path)
        };
        assert_eq!(super::receipt_hash::receipt_hash(&path, metadata, pinned).as_deref(), expected, "{case}");
    }
}

#[test]
fn the_files_are_verified_again_before_the_model_loads() {
    let order = std::cell::RefCell::new(Vec::new());
    let loaded = verified_before_load(|| { order.borrow_mut().push("verify"); Ok(()) },
                                      || { order.borrow_mut().push("load"); Ok(7) });
    assert_eq!(loaded.unwrap(), 7);
    assert_eq!(*order.borrow(), ["verify", "load"]);
    let changed = verified_before_load::<i32>(|| Err(invalid("judge package file hash differs")),
                                              || panic!("a changed package never loads"));
    assert_eq!(changed, Err(WalkFailure::Failed(FactExtractionError::InvalidRequest(
        "judge package files changed before the model loaded".into()))));
    let refused = verified_before_load::<i32>(|| Ok(()), || Err(WalkFailure::Refused("cpu: memory budget".into())));
    assert_eq!(refused, Err(WalkFailure::Refused("cpu: memory budget".into())));
}

#[test]
fn a_model_load_failure_is_an_invalid_package_unless_the_engine_refused_it() {
    let mapped = load_failure_is_invalid(FactExtractionError::InferenceFailed("model judge: x".into()));
    assert!(matches!(mapped, FactExtractionError::InvalidRequest(r) if r == "model judge: x"));
    let kept = load_failure_is_invalid(FactExtractionError::InvalidRequest("y".into()));
    assert!(matches!(kept, FactExtractionError::InvalidRequest(r) if r == "y"));
    let refused = load_failure_is_invalid(FactExtractionError::Unavailable("cross-encoder judge: refused".into()));
    assert!(matches!(refused, FactExtractionError::Unavailable(r) if r == "cross-encoder judge: refused"));
}

struct FailingLoader(std::sync::Mutex<Vec<FactExtractionError>>, AtomicUsize);
impl LoadJudge for FailingLoader {
    fn load_judge(&self) -> Result<Arc<dyn FactJudge>, FactExtractionError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        Err(self.0.lock().unwrap().remove(0))
    }
}

#[test]
fn a_lazy_judge_keeps_an_invalid_load_and_loads_again_after_a_refusal() {
    use FactExtractionError::{InvalidRequest, Unavailable};
    let rows = [
        ("refused", [Unavailable("cross-encoder judge: refused".into()), InvalidRequest("model judge: y".into())],
         [Unavailable("cross-encoder judge: refused".into()), InvalidRequest("model judge: y".into())], 2),
        ("invalid", [InvalidRequest("model judge: x".into()), Unavailable("cross-encoder judge: refused".into())],
         [InvalidRequest("model judge: x".into()), InvalidRequest("model judge: x".into())], 1),
    ];
    let candidate = FactJudgeCandidate { template: "sea".into(), variant: None, fields: Default::default() };
    for (name, failures, expected, loads) in rows {
        let judge = LazyFactJudge { loader: FailingLoader(std::sync::Mutex::new(failures.into()), AtomicUsize::new(0)), loaded: KeptLoad::new() };
        for (call, expected) in expected.iter().enumerate() {
            assert_eq!(judge.judge(&candidate, "span", &FactSourceAccess::LOCAL_ONLY).as_ref().err(), Some(expected), "{name} call {call}");
        }
        assert_eq!(judge.loader.1.load(Ordering::SeqCst), loads, "{name}");
    }
}

#[test]
fn a_judge_that_pins_an_absent_receipt_loads_without_it() {
    use super::FactJudgePackage;
    use model_runtime_kit::{export_receipt::MAXIMUM_BYTES, RuntimeFailure};
    use sha2::{Digest, Sha256};
    let receipt = br#"{"schema_version":1,"measured_peak_bytes":1000000000}"#;
    let maximum = vec![b' '; usize::try_from(MAXIMUM_BYTES).unwrap()];
    let oversized = vec![b' '; usize::try_from(MAXIMUM_BYTES + 1).unwrap()];
    let pin = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let rows: [(&str, Option<&[u8]>, &[u8], bool, Result<Option<RuntimeFailure>, &str>); 6] = [
        ("pinned receipt absent", None, receipt, false, Ok(None)),
        ("pinned receipt with other bytes", Some(b"{}"), receipt, false, Err("judge package file hash differs")),
        ("another pinned file absent", None, receipt, true, Err("judge package file set differs")),
        ("oversized receipt in place of its pin", Some(&oversized), receipt, false, Ok(Some(RuntimeFailure::UnsupportedPackage))),
        ("receipt of exactly the maximum in place of its pin", Some(&maximum), receipt, false, Err("judge package file hash differs")),
        ("receipt of exactly the maximum matching its pin", Some(&maximum), &maximum, false, Ok(None)),
    ];
    for (case, written, pinned_receipt, pin_notes, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let table = br#"{"default_confidence":0.25,"entries":[]}"#;
        std::fs::write(dir.path().join("stub_judge_table.json"), table).unwrap();
        if let Some(bytes) = written {
            std::fs::write(dir.path().join("export-receipt.json"), bytes).unwrap();
        }
        let mut pins = serde_json::json!({"stub_judge_table.json": pin(table), "export-receipt.json": pin(pinned_receipt)});
        if pin_notes {
            pins["notes.txt"] = serde_json::json!(pin(b"notes"));
        }
        let manifest = serde_json::json!({"schema_version": 2, "architecture": "stub-judge-v1", "prompt_format": "stub",
            "template_sha256": "t", "files_sha256": pins});
        std::fs::write(dir.path().join("judge_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        match (FactJudgePackage::load(dir.path(), "t"), expected) {
            (Ok(package), Ok(Some(expected_error))) => {
                assert_eq!(crate::fact_judge_runtime::descriptor(&package).err(), Some(expected_error), "{case}");
            }
            (Ok(package), Ok(None)) => {
                let descriptor = crate::fact_judge_runtime::descriptor(&package).unwrap_or_else(|error| panic!("{case}: {error:?}"));
                let expected_assets = if written.is_some() {
                    vec!["judge/export-receipt.json", "judge/judge_manifest.json", "judge/stub_judge_table.json"]
                } else {
                    vec!["judge/judge_manifest.json", "judge/stub_judge_table.json"]
                };
                assert_eq!(descriptor.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), expected_assets, "{case}");
                assert_eq!(descriptor.estimated_peak_bytes, descriptor.installed_bytes, "{case}");
            }
            (Err(error), Err(reason)) => assert_eq!(error, FactExtractionError::InvalidRequest(reason.into()), "{case}"),
            (loaded, expected) => assert_eq!(loaded.map(|_| ()), expected.map(|_| ())
                .map_err(|reason| FactExtractionError::InvalidRequest(reason.into())), "{case}"),
        }
    }
}
