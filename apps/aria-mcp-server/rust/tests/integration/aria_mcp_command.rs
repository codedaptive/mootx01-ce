use crate::support::{Mootx01Env, Scratch};
use std::process::{Command, Stdio};

pub(crate) fn aria_mcp_command(
    scratch: &Scratch,
    arguments: &[&str],
    inherited: Mootx01Env,
    overrides: &[(&str, Option<&str>)],
) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aria-mcp"));
    if let Mootx01Env::Cleared = inherited {
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("MOOTX01_") {
                command.env_remove(key);
            }
        }
    }
    command
        .args(arguments)
        .env("HOME", &scratch.0)
        .env("XDG_DATA_HOME", &scratch.0)
        .current_dir(&scratch.0)
        .stdin(Stdio::null());
    for &(key, value) in overrides {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command
}
