//! svc_smoke — Windows Task Scheduler smoke for the service backend's
//! registration, start, restart, and unregister operations and launcher quoting.
//!
//! Uses the current debug binary with `LOCALAPPDATA` redirected to scratch in
//! both this process and the task command. The catalog, estate, daemon.port,
//! and hidden VBScript launcher therefore resolve below scratch, not the
//! installed configuration. The task name is always `mootx01-svc-smoke`.
//!
//! Requires Windows; cross-compilation alone does not prove startup or binding
//! without installed models and client settings in the scratch configuration.
//! On success the task is stopped and unregistered; scratch deletion is
//! best-effort. A failure after registration may leave the smoke task behind.

#[path = "../tests/support/scratch.rs"]
mod scratch;

#[cfg(target_os = "windows")]
fn main() {
    use genius_locus_kit::EstateCatalog;
    use mootx01_cli::core::service;
    use scratch::ScratchDir;
    use std::time::{Duration, Instant};

    // Examples get no CARGO_BIN_EXE_* from cargo (that is integration-test
    // only), so the binary is located by hand. CARGO_TARGET_DIR is honored
    // because the repo shares one target directory per checkout; without it,
    // cargo's per-workspace default puts the binary under ./target.
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap().join("target"));
    let exe = target_dir.join("debug/mootx01.exe");
    assert!(exe.exists(), "build the Windows debug binary first (missing {})", exe.display());

    let scratch = ScratchDir::new("moot-svc-smoke");
    std::fs::create_dir_all(&scratch).unwrap();
    let scratch_str = scratch.to_str().expect("scratch path must be valid Unicode");
    assert!(
        scratch_str.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '\\' | ':' | '.' | '_' | '-' | '~' | ' ')),
        "scratch path must be cmd.exe-safe"
    );

    const TASK: &str = "mootx01-svc-smoke"; // never the real task name
    // vault_on=true: smoke uses the default vault-on posture.
    let (exec, arg) = service::daemon_task_command(&exe.display().to_string(), true);
    const CMD_PREFIX: &str = "/c \"";
    assert!(arg.starts_with(CMD_PREFIX), "unexpected daemon task command prefix");
    let arg = format!("{CMD_PREFIX}set LOCALAPPDATA={scratch_str}&& {}", &arg[CMD_PREFIX.len()..]);
    // The task needs its own assignment; the caller's also isolates the .vbs.
    std::env::set_var("LOCALAPPDATA", scratch_str);
    let configuration = EstateCatalog::configuration_directory();
    assert!(configuration.starts_with(scratch.path()), "configuration must stay below scratch");
    println!("action: {exec} {arg}");

    // register_task also starts the task.
    match service::register_task(TASK, &exec, &arg) {
        service::RegisterOutcome::Registered(p) => println!("registered: {}", p.display()),
        other => panic!("register failed: {other:?}"),
    }

    // The daemon writes daemon.port once it binds (hunting from 4242).
    let port_file = configuration.join("daemon.port");
    let deadline = Instant::now() + Duration::from_secs(30);
    let port = loop {
        if let Ok(s) = std::fs::read_to_string(&port_file) {
            if let Ok(p) = s.trim().parse::<u16>() {
                break p;
            }
        }
        assert!(Instant::now() < deadline, "daemon.port never appeared — task did not start");
        std::thread::sleep(Duration::from_millis(500));
    };
    println!("daemon up on port {port}");

    service::restart_task(TASK).expect("restart_task");
    println!("restarted");

    // Contract: the task is gone afterwards. A hard /End may skip the daemon's
    // own port-file cleanup; that stale file is status's job, not this smoke's.
    let existed = service::unregister_task(TASK).expect("unregister_task");
    assert!(existed, "task should have existed");
    let gone = service::unregister_task(TASK).expect("second unregister");
    assert!(!gone, "task should be gone");
    println!("unregistered clean");

    println!("svc_smoke: OK");
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("svc_smoke is Windows-only");
}
