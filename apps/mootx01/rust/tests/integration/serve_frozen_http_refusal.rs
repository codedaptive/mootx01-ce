//! Frozen HTTP serving must refuse without writing. This integration test spawns
//! the real binary against a real registered estate in a scratch configuration.

#[path = "../support/run_bounded.rs"]
mod run_bounded;
#[path = "../support/scratch.rs"]
mod scratch;
#[path = "../support/snapshot.rs"]
mod snapshot;
#[path = "../support/visit.rs"]
mod visit;

use std::fs;

use run_bounded::run_bounded;
use scratch::ScratchDir;
use snapshot::snapshot;

#[test]
fn serve_frozen_http_refuses_without_writes() {
    let cases: [(&str, &[&str], bool); 2] = [
        ("environment", &["serve", "--db", "work", "--http", "auto"], true),
        ("flag", &["serve", "--db", "work", "--frozen", "--http", "auto"], false),
    ];
    let mut failures = Vec::new();
    for (name, args, frozen_env) in cases {
        let result = std::panic::catch_unwind(|| {
            let root = ScratchDir::new("serve-frozen-http");
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("data")).unwrap();
            let (status, stdout, stderr) = run_bounded(&root,
                &["db", "create", "work", "--no-encrypt", "--no-sensitive-tiers"], false);
            assert_eq!(status.code(), Some(0), "fixture failed: {stdout}\n{stderr}");
            let config = root.join("data/mootx01");
            let before = snapshot(&config);
            assert!(!before.is_empty(), "fixture must create configuration files");
            let (status, stdout, stderr) = run_bounded(&root, args, frozen_env);
            assert_eq!(status.code(), Some(1), "{name}: stderr: {stderr}");
            assert_eq!(stdout, "", "{name}: stdout");
            assert!(stderr.lines().any(|line| line == "mootx01 serve fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio."), "{name}: stderr: {stderr}");
            assert_eq!(snapshot(&config), before, "{name}: configuration files changed");
        });
        match result {
            Ok(()) => eprintln!("{name}: passed"),
            Err(_) => { eprintln!("{name}: failed"); failures.push(name); }
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
