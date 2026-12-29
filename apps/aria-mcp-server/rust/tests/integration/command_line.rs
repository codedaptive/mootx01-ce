// codechi:test zit
//! Binary command-line output, catalog refusal, and transient plaintext notice pins.

use genius_locus_kit::EstateRecord;
use crate::support::{run_aria_mcp, Mootx01Env, Scratch};

// The binary's USAGE constant is not accessible from integration tests.
const USAGE: &str = "usage: aria-mcp [--db <name>|<dir>/<name>] [--in-memory]";

#[test]
fn invalid_http_port_is_a_startup_failure() {
    let mut failures = 0;
    for (arguments, port) in [
        (&[][..], "bogus"),
        (&["--in-memory"][..], "bogus"),
        (&["--db", "nosuch"][..], "+80"),
        (&["--db", "nosuch"][..], "65536"),
        (&["--db", "nosuch"][..], " 80"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let scratch = Scratch::new();
            let output = run_aria_mcp(
                &scratch, arguments, Mootx01Env::Cleared,
                &[("MOOTX01_HTTP_PORT", Some(port))],
            );
            assert_eq!(output.status.code(), Some(1), "arguments={arguments:?} port={port:?}");
            assert!(output.stdout.is_empty(), "arguments={arguments:?} port={port:?}");
            assert_eq!(
                output.stderr,
                format!("ARIA_MCP fatal: MOOTX01_HTTP_PORT='{port}' is not a valid TCP port (0–65535).\n").as_bytes(),
                "arguments={arguments:?} port={port:?}"
            );
            assert_eq!(std::fs::read_dir(&scratch.0).expect("read scratch").count(), 0,
                       "arguments={arguments:?} port={port:?}");
        });
        if result.is_err() { failures += 1; }
    }
    assert_eq!(failures, 0, "invalid port rows failed");
}

#[test]
fn leading_zero_http_port_passes_the_port_check() {
    let scratch = Scratch::new();
    let output = run_aria_mcp(
        &scratch, &["--db", "nosuch"], Mootx01Env::Cleared,
        &[("MOOTX01_HTTP_PORT", Some("080"))],
    );
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    assert_eq!(output.status.code(), Some(1));
    assert!(!stderr.contains("is not a valid TCP port"), "stderr: {stderr}");
    assert!(stderr.contains("'nosuch' is not a registered estate"), "stderr: {stderr}");
}

/// SPEC §3 item 1, §9 item 1 and §10: help prints on stdout without opening
/// anything. Moving catalog open before help would leave scratch nonempty.
#[test]
fn help_prints_the_usage_line_on_stdout_and_opens_nothing() {
    let scratch = Scratch::new();
    let output = run_aria_mcp(&scratch, &["--help"], Mootx01Env::Cleared, &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, format!("{USAGE}\n").as_bytes());
    assert!(output.stderr.is_empty());
    assert_eq!(std::fs::read_dir(&scratch.0).expect("read scratch").count(), 0);
}

/// SPEC §4 items 3–4 and §10, S-14: a live unknown name is refused even
/// with in-memory selected. Skipping catalog selection for in-memory fails it.
#[test]
fn live_unknown_db_is_refused_with_exit_one() {
    for arguments in [&["--db", "nosuch"][..], &["--in-memory", "--db", "nosuch"][..]] {
        let scratch = Scratch::new();
        let output = run_aria_mcp(&scratch, arguments, Mootx01Env::Cleared, &[]);
        let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
        assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
        assert!(output.stdout.is_empty());
        let lines: Vec<_> = stderr.lines().collect();
        assert_eq!(lines.len(), 1, "stderr: {stderr}");
        assert!(lines[0].starts_with("aria-mcp: "), "stderr: {stderr}");
        assert!(lines[0].contains("'nosuch' is not a registered estate"), "stderr: {stderr}");
    }
}

/// SPEC §3 item 3, S-3 and INTERFACE §2.3: an unknown argument exits one
/// with the exact stderr and opens nothing. Printing usage on stdout fails it.
#[test]
fn refused_command_line_exits_one_from_the_binary() {
    let scratch = Scratch::new();
    let output = run_aria_mcp(&scratch, &["--bogus"], Mootx01Env::Cleared, &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, format!("aria-mcp: unexpected argument \"--bogus\"\n{USAGE}\n").as_bytes());
    assert_eq!(std::fs::read_dir(&scratch.0).expect("read scratch").count(), 0);
}

/// SPEC §6 item 2 and S-17: a transient open passes posture reporting without
/// a plaintext-creation notice. Removing the registered-only gate fails it.
/// GLK `estate_open_posture/resolve_file.rs:131-133` resolves `NewPlaintextDeclared`; the
/// directory is absent to EstateEncryption (`rust/src/lib.rs:770-774`). The
/// failed SQLite open is GLK's `sqlite_file` refusing the directory at the
/// database path (AriaMcpKit `classify_sqlite_estate`, `estate_registry.rs:1223`;
/// the text ends `: the database path <path> is a directory, not a database
/// file`), under the kept prefix `aria-mcp: cannot open SQLite estate at `,
/// which is all this test pins.
#[test]
fn transient_opening_prints_no_plaintext_creation_line() {
    let scratch = Scratch::new();
    let estate = scratch.0.join("est/x");
    let database = EstateRecord::new("x", &estate).database_path();
    std::fs::create_dir_all(&database).expect("create directory at database path");
    assert!(std::fs::metadata(&database).expect("database directory metadata").len() > 0);
    let output = run_aria_mcp(
        &scratch,
        &["--db", estate.to_str().expect("UTF-8 estate path")],
        Mootx01Env::Cleared,
        &[],
    );
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.lines().any(|line| line == format!("aria-mcp: estate 'x' [Transient] at {}", estate.display())), "stderr: {stderr}");
    assert!(stderr.lines().any(|line| line.starts_with("aria-mcp: cannot open SQLite estate at ")), "stderr: {stderr}");
    assert!(!stderr.lines().any(|line| line.contains("creating estate UNENCRYPTED")), "stderr: {stderr}");
}
