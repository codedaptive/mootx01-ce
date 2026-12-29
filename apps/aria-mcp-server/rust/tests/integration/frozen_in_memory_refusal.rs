// codechi:test zit
//! Binary-level frozen refusals must precede every catalog write: frozen with
//! `--in-memory`, and frozen with a non-empty `MOOTX01_HTTP_PORT`, are refused
//! before the catalog opens.

use crate::support::{run_aria_mcp, Mootx01Env, Scratch};

const REFUSAL: &str = "ARIA_MCP fatal: frozen mode requires an existing estate over stdio.";

fn assert_frozen_refusal(arguments: &[&str], http_port: Option<&str>) {
    let scratch = Scratch::new();
    let output = run_aria_mcp(
        &scratch,
        arguments,
        Mootx01Env::Inherited,
        &[("MOOTX01_FROZEN", Some("1")), ("MOOTX01_HTTP_PORT", http_port)],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(output.stdout.is_empty(), "stdout: {}", String::from_utf8_lossy(&output.stdout));
    assert_eq!(stderr, format!("{REFUSAL}\n"));
    let entries = std::fs::read_dir(&scratch.0)
        .expect("read scratch directory")
        .map(|entry| entry.expect("read scratch entry").path())
        .collect::<Vec<_>>();
    assert!(entries.is_empty(), "startup wrote to scratch: {entries:?}");
}

#[test]
fn frozen_in_memory_exits_before_catalog_writes() {
    assert_frozen_refusal(&["--in-memory"], None);
}

#[test]
fn frozen_in_memory_refusal_precedes_unknown_db() {
    assert_frozen_refusal(&["--in-memory", "--db", "nosuch"], None);
}

#[test]
fn frozen_with_http_port_exits_before_catalog_writes() {
    assert_frozen_refusal(&[], Some("8080"));
}
