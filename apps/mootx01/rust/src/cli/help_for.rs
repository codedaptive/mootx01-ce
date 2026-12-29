//! `help_for`: the help page key for `mootx01 help <subcommand>`.

use super::UsageError;

pub(super) fn help_for(s: &str) -> Result<&'static str, UsageError> {
    match s {
        "serve" => Ok("serve"),
        "install" => Ok("install"),
        "uninstall" => Ok("uninstall"),
        "db" => Ok("db"),
        "preference" => Ok("preference"),
        "facts" => Ok("facts"),
        "recall-effort" => Ok("recall-effort"),
        "candidate-pick" => Ok("candidate-pick"),
        "jev-judge" => Ok("jev-judge"),
        "models" => Ok("models"),
        "status" => Ok("status"),
        "query" => Ok("query"),
        "botlink" => Ok("botlink"),
        "botlink ping" => Ok("botlink ping"),
        "botlink list" => Ok("botlink list"),
        "botlink call" => Ok("botlink call"),
        "botlink rpc" => Ok("botlink rpc"),
        "proxy" => Ok("proxy"),
        "drain" => Ok("drain"),
        "reindex" => Ok("reindex"),
        "dream" => Ok("dream"),
        "upgrade" => Ok("upgrade"),
        "unlock" => Ok("unlock"),
        "lock" => Ok("lock"),
        "manager-lane" | "manager-lane setup" => Ok("manager-lane"),
        "enable" => Ok("enable"),
        "disable" => Ok("disable"),
        "hook-capture" => Ok("hook-capture"),
        "codex-memory" | "codex-memory doctor" | "codex-memory import-chronicle" => Ok("codex-memory"),
        other => Err(UsageError(format!("Error: unknown subcommand '{other}'."))),
    }
}
