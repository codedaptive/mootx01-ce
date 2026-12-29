use serving_lib::GateLivenessFailure;
use aria_mcp::runtime::{MountSkipReason, MountSkipReport};
use mootx01_cli::core::gate_liveness_exit::{install, keep_marker, report, Configuration};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn dead_gate_ends_resident_and_removes_markers() {
    if let Some(dir) = std::env::var_os("MOOTX01_GATE_LIVENESS_EXIT_CHILD") {
        let dir = PathBuf::from(dir);
        let skipped = dir.join("skipped").join("estate.pid");
        assert!(install(Configuration {
            host: "mootx01 serve".into(),
            markers: vec![dir.join("estate.pid"), skipped.clone(), dir.join("daemon.port")],
        }));
        keep_marker(&MountSkipReport {
            line: "skipped mount".into(),
            estate_uuid: None,
            marker: Some(skipped),
            reason: MountSkipReason::OpenFailed,
        });
        // Separate the report from libtest's current test-name prefix.
        println!();
        report(GateLivenessFailure {
            bound: Duration::from_secs(900),
            stalled_for: Duration::from_secs(912),
            max_concurrent: 64,
            max_queued: 256,
        });
        for _ in 0..60 {
            std::thread::sleep(Duration::from_secs(1));
        }
        panic!("gate liveness exit did not terminate the child");
    }

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let path = std::env::temp_dir().join(format!("mootx01-gate-liveness-exit-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let dir = Scratch(path);
    let pid = dir.0.join("estate.pid");
    let port = dir.0.join("daemon.port");
    let skipped = dir.0.join("skipped").join("estate.pid");
    std::fs::create_dir(dir.0.join("skipped")).unwrap();
    std::fs::write(&pid, "pid").unwrap();
    std::fs::write(&port, "port").unwrap();
    std::fs::write(&skipped, "pid").unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["dead_gate_ends_resident_and_removes_markers", "--exact", "--nocapture", "--test-threads=1"])
        .env("MOOTX01_GATE_LIVENESS_EXIT_CHILD", &dir.0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let _ = child.wait();
            panic!("gate liveness child did not exit within 60 seconds");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(75));
    assert!(!pid.exists());
    assert!(!port.exists());
    assert!(skipped.exists());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stdout.lines().any(|line| line == r#"{"mode":"resident","moduleDigest":"a56fd01ae293596aebea33edd058efc0eef55ab805e3718df6b40c0a4a90ddca","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#), "stdout: {stdout:?}");
    assert!(stderr.lines().any(|line| line == "mootx01 serve fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it"), "stderr: {stderr:?}");
}
