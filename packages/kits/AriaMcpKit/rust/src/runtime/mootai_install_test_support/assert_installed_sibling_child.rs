//! assert_installed_sibling_child.rs — proves the builder installed and launched the sibling
//! `mootai` fixture and that the child process was reaped.

pub fn assert_installed_sibling_child(root: &std::path::Path) {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let child = crate::process_model_runtime::mootai_child().expect("the builder installed no mootai child");
    let descriptor = serde_json::from_value(serde_json::json!({
        "packageID": "install-probe", "checkpointRevision": "r", "assets": [], "tokenizerHash": "",
        "architecture": "arctic-finder-member-v1", "precision": "fp16", "backendABI": "arctic-finder-member-v1",
        "adapterVersion": "a", "supportedTaskKinds": ["classification"], "languages": ["en"],
        "inputLimit": 65536, "outputLimit": 0, "installedBytes": 2, "estimatedPeakBytes": 100
    })).unwrap();
    assert!(child.load_backend(&descriptor, None).is_err(), "the fixture exits without answering");
    assert!(child.child_launches() >= 1);
    let executable = std::env::current_exe().unwrap();
    let expected = moot_product_identity::installed_share::mootai_executable(&executable);
    assert_eq!(expected, root.join("mootai"));
    let launches = std::fs::read_to_string(root.join("mootai.launches")).unwrap();
    assert!(!launches.is_empty());
    for launch in launches.lines() {
        let fields: Vec<_> = launch.split('\t').collect();
        assert_eq!(fields.len(), 3, "{launch}");
        assert_eq!(std::path::Path::new(fields[0]), expected);
        assert_eq!(fields[1], "serve");
        let pid: u32 = fields[2].parse().unwrap();
        assert!(pid > 0 && pid != std::process::id());
        // MootAIChild owns this PID's wait handle; it exposes no reap event.
        // The OS probe checks actual reaping, not only its running flag, and
        // ends when the PID is gone; the shared hang backstop bounds it.
        let deadline = Instant::now() + crate::build_serial::test_process::HANG_BACKSTOP;
        while Command::new("/bin/kill").args(["-0", fields[2]])
            .stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap().success() {
            assert!(Instant::now() < deadline, "fixture process {pid} was not reaped");
            std::thread::sleep(Duration::from_millis(10));
        }
        eprintln!("installed sibling child proven: {launch}");
    }
    let _ = child.stop_if_unused();
    assert!(!child.is_running());
}
