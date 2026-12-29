//! `parse`: argv (without the program name) into a `Command`.

use super::{
    expect_help_or_end, help_for, parse_botlink, parse_db, parse_disable, parse_dream, parse_drain,
    parse_enable, parse_facts, parse_install, parse_jev_judge, parse_manager_lane, parse_models,
    parse_preference, parse_proxy, parse_query, parse_recall_setting, parse_reindex, parse_serve,
    parse_uninstall, parse_unlock, parse_upgrade, read_long_option, root_usage, Command, UsageError,
};

/// Parse argv (without the program name) into a Command.
pub fn parse(args: &[String]) -> Result<Command, UsageError> {
    let mut it = args.iter().peekable();

    let first = match it.next() {
        // Bare invocation on a terminal: root usage on stdout, exit 0
        // (main.rs). A bare pipe never gets here — it was routed to `serve`.
        None => return Ok(Command::Help),
        Some(a) => a.as_str(),
    };

    match first {
        "--version" => Ok(Command::Version),
        "--help" | "-h" | "help" => match it.next() {
            None => Ok(Command::Help),
            Some(s) => help_for(s).map(Command::HelpFor),
        },
        "serve" => parse_serve(&mut it),
        "install" => parse_install(&mut it),
        "uninstall" => parse_uninstall(&mut it),
        "db" => parse_db(&mut it),
        "preference" => parse_preference(&mut it),
        "facts" => parse_facts(&mut it),
        "recall-effort" => parse_recall_setting(&mut it, "recall-effort"),
        "candidate-pick" => parse_recall_setting(&mut it, "candidate-pick"),
        "jev-judge" => parse_jev_judge(&mut it),
        "models" => parse_models(&mut it),
        "status" => {
            if let Some(h) = expect_help_or_end(&mut it, "status")? {
                return Ok(h);
            }
            Ok(Command::Status)
        }
        "query" => parse_query(&mut it),
        "botlink" => parse_botlink(&mut it),
        "proxy" => parse_proxy(&mut it),
        "drain" => parse_drain(&mut it),
        "reindex" => parse_reindex(&mut it),
        "dream" => parse_dream(&mut it),
        "upgrade" => parse_upgrade(&mut it),
        "unlock" => parse_unlock(&mut it),
        "lock" => {
            if let Some(h) = expect_help_or_end(&mut it, "lock")? {
                return Ok(h);
            }
            Ok(Command::Lock)
        }
        "manager-lane" => parse_manager_lane(&mut it),
        "enable" => parse_enable(&mut it),
        "disable" => parse_disable(&mut it),
        "hook-capture" => {
            // No flags — reads everything from stdin.
            if let Some(h) = expect_help_or_end(&mut it, "hook-capture")? {
                return Ok(h);
            }
            Ok(Command::HookCapture)
        }
        "codex-hook" => {
            let event = it.next().ok_or_else(|| UsageError(
                "Error: 'codex-hook' requires an event name.".into()))?.to_string();
            if it.next().is_some() {
                return Err(UsageError("Error: unexpected argument for 'codex-hook'.".into()));
            }
            Ok(Command::CodexHook { event })
        }
        "codex-memory" => {
            let sub = it.next().ok_or_else(|| UsageError(
                "Error: 'codex-memory' requires a subcommand: doctor | import-chronicle".into()))?;
            match sub.as_str() {
                "doctor" => {
                    if let Some(a) = it.next() {
                        if a == "--help" || a == "-h" {
                            return Ok(Command::HelpFor("codex-memory doctor"));
                        }
                        return Err(UsageError(
                            "Error: 'codex-memory doctor' takes no arguments.".into()));
                    }
                    Ok(Command::CodexMemoryDoctor)
                }
                "import-chronicle" => {
                    let mut yes = false;
                    while let Some(arg) = it.next() {
                        let (arg, _) = read_long_option(arg, &mut it, "codex-memory import-chronicle", &[], &["--yes"])?;
                        match arg {
                            "--yes" | "-y" => yes = true,
                            "--help" | "-h" => return Ok(Command::HelpFor("codex-memory import-chronicle")),
                            other => return Err(UsageError(format!(
                                "Error: unknown flag '{other}' for 'codex-memory import-chronicle'."))),
                        }
                    }
                    Ok(Command::CodexMemoryImportChronicle { yes })
                }
                "--help" | "-h" => Ok(Command::HelpFor("codex-memory")),
                other => Err(UsageError(format!(
                    "Error: unknown subcommand '{other}' for 'codex-memory'. Use: doctor | import-chronicle"))),
            }
        }
        other => Err(UsageError(format!(
            "Error: unknown subcommand '{other}'.\n\n{}",
            root_usage()
        ))),
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
