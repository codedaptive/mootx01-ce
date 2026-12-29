//! `parse_install`: the `mootx01 install` flags.

use super::{read_long_option, unexpected, Args, Command, ExistingDbArg, InstallDepthArg, Location, UsageError};

pub(super) fn parse_install(it: &mut Args) -> Result<Command, UsageError> {
    let mut target = None;
    let mut location = Location::Global;
    let (mut yes, mut grant_permissions, mut no_permissions, mut no_mgr, mut no_daemon) =
        (false, false, false, false, false);
    // At-rest encryption opt-out for the default estate. Encrypted is the
    // default; the flag records a marker the open posture honors on create.
    let mut no_encrypt = false;
    // vault_on tracks the net choice: true = vault enabled (the default).
    // --vault-off sets it false; --vault-on is a no-op but is accepted for
    // symmetry. If both appear, --vault-off wins (last-write wins in the loop,
    // but --vault-off always sets false regardless of order, so it dominates).
    let mut vault_on = true;
    // §4.4 integration depth. None until --mode is seen.
    let mut depth: Option<InstallDepthArg> = None;
    // Existing-database disposition. None until --reuse-db/--replace-db is
    // seen; the two flags are mutually exclusive because they resolve the
    // same question in opposite directions.
    let mut db: Option<ExistingDbArg> = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(
            a,
            it,
            "install",
            &["--target", "--location", "--mode"],
            &[
                "--yes", "--grant-permissions", "--no-permissions", "--no-mgr",
                "--no-daemon", "--no-encrypt", "--vault-on", "--vault-off",
                "--reuse-db", "--replace-db",
            ],
        )?;
        match a {
            "--target" => {
                let v = value.unwrap();
                target = Some(v.split(',').map(|s| s.trim().to_string()).collect());
            }
            "--location" => {
                let v = value.unwrap();
                location = match v.as_str() {
                    "global" => Location::Global,
                    "local" => Location::Local,
                    other => {
                        return Err(UsageError(format!(
                            "Error: '--location' must be 'global' or 'local', got '{other}'."
                        )))
                    }
                };
            }
            // §4.4: integration depth. Honored in both silent and guided modes.
            "--mode" => {
                let v = value.unwrap();
                depth = Some(match v.as_str() {
                    "server" => InstallDepthArg::Server,
                    "skills" => InstallDepthArg::Skills,
                    "plugin" => InstallDepthArg::Plugin,
                    other => {
                        return Err(UsageError(format!(
                            "Error: '--mode' must be 'server', 'skills', or 'plugin', got '{other}'."
                        )))
                    }
                });
            }
            "--yes" | "-y" => yes = true,
            "--grant-permissions" => grant_permissions = true,
            "--no-permissions" => no_permissions = true,
            "--no-mgr" => no_mgr = true,
            "--no-daemon" => no_daemon = true,
            "--no-encrypt" => no_encrypt = true,
            // vault surface toggle. --vault-off wins over --vault-on
            // when both are present (the safer choice). --vault-on is explicit
            // opt-in to the default and is accepted for symmetry / scripting.
            "--vault-on" => { /* vault_on already true; explicit for clarity */ }
            "--vault-off" => vault_on = false,
            "--reuse-db" | "--replace-db" => {
                let this = if a == "--reuse-db" { ExistingDbArg::Reuse } else { ExistingDbArg::Replace };
                if matches!(db, Some(prior) if prior != this) {
                    return Err(UsageError(
                        "Error: '--reuse-db' and '--replace-db' are mutually exclusive.".into(),
                    ));
                }
                db = Some(this);
            }
            "--help" | "-h" => return Ok(Command::HelpFor("install")),
            other => return Err(unexpected(other, "install")),
        }
    }
    Ok(Command::Install { target, location, yes, grant_permissions, no_permissions, no_mgr, no_daemon, vault_on, depth, db, no_encrypt })
}

#[cfg(test)]
#[path = "parse_install_tests.rs"]
mod tests;
