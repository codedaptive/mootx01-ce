use super::apply_settings::apply_settings;
use super::decide_enable::decide_enable;
use super::enable_decision::EnableDecision;
use super::enable_failure::EnableFailure;
use super::*;
use std::io::BufRead;

pub fn enable(
    home: &Path,
    yes: bool,
    ingest_all: bool,
    daemon: &dyn DaemonHttp,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), EnableFailure> {
    let port = crate::core::daemon_client::resolved_port();
    if !daemon.alive(port) {
        write!(
            err,
            concat!(
                "  ✗ MOOTx01 daemon not reachable at port {port}.\n",
                "  Run `mootx01 serve` or check that the daemon is installed and running.\n",
                "  Harness Memory Mode without a reachable estate would leave the session\n",
                "  with no memory at all — refusing to enable.\n",
            ),
            port = port
        )
        .map_err(|e| EnableFailure::Failed(write_error(e)))?;
        return Err(EnableFailure::Refused);
    }
    enable_with_daemon(home, port, yes, ingest_all, daemon, input, out).map_err(EnableFailure::Failed)
}

fn enable_with_daemon(
    home: &Path,
    port: u16,
    yes: bool,
    ingest_all: bool,
    daemon: &dyn DaemonHttp,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<(), String> {
    let claude_dir = home.join(".claude");
    let settings_path = claude_dir.join("settings.json");
    let hook_path = hook_script_path_for_home(home);

    let decision = decide_enable(|| read_settings(&settings_path), yes, &hook_path, input, out)?;
    let EnableDecision::Proceed(current) = decision else {
        return Ok(());
    };

    let merged = merge_settings(current.clone(), &hook_path.to_string_lossy());
    let settings_existed = settings_path.exists();
    let settings_line = match (apply_settings(&settings_path, &current, &merged)?, settings_existed) {
        (true, true) => "  ✓ ~/.claude/settings.json updated (backup written)\n",
        (true, false) => "  ✓ ~/.claude/settings.json updated\n",
        (false, _) => "  · ~/.claude/settings.json already configured (no changes)\n",
    };
    out.write_all(settings_line.as_bytes()).map_err(write_error)?;

    let binary_path = std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|e| {
            eprintln!("  Warning: could not resolve binary path ({e}); hook will use PATH-relative mootx01");
            "mootx01".to_string()
        });
    install_hook_script(&hook_path, &binary_path)?;
    writeln!(out, "  ✓ hook installed: {}", hook_path.display()).map_err(write_error)?;

    install_claude_md_sentinel(&claude_dir)?;
    write!(
        out,
        "  ✓ memory-governance block merged into ~/.claude/CLAUDE.md\n  ✓ Harness Memory Mode enabled\n\n"
    )
    .map_err(write_error)?;

    run_ingest_sweep(daemon, port, &claude_dir, ingest_all, input, out);

    Ok(())
}

fn write_error(e: io::Error) -> String {
    format!("write output: {e}")
}

fn install_claude_md_sentinel(claude_dir: &Path) -> Result<(), String> {
    let claude_md = claude_dir.join("CLAUDE.md");
    let current = if claude_md.exists() {
        fs::read_to_string(&claude_md)
            .map_err(|e| format!("read CLAUDE.md: {e}"))?
    } else {
        String::new()
    };
    let updated = install_sentinel(&current);
    if updated != current {
        fs::create_dir_all(claude_dir)
            .map_err(|e| format!("create claude dir: {e}"))?;
        fs::write(&claude_md, updated.as_bytes())
            .map_err(|e| format!("write CLAUDE.md: {e}"))?;
    }
    Ok(())
}
