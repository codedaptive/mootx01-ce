use crate::cli::ExistingDbArg;

use super::DbDecision;

/// Resolve the flag/prompt matrix for an existing database.
///
/// - `flag`        — explicit `--reuse-db` / `--replace-db`.
/// - `yes`         — `--yes` answers the reuse-or-replace prompt with its
///                   default (reuse, non-destructive) instead of asking, and
///                   skips the typed destruction confirmation — but only when
///                   the choice itself was explicit (`--replace-db`). Under
///                   `--yes` with no explicit flag, replace is unreachable.
/// - `interactive` — stdin is a terminal.
/// - `choose`      — interactive reuse-or-replace prompt; true = replace.
/// - `confirm`     — the typed-'yes' destruction gate for replace.
pub(crate) fn decide_existing_db(
    flag: Option<ExistingDbArg>,
    yes: bool,
    interactive: bool,
    choose: impl FnOnce() -> bool,
    confirm: impl FnOnce() -> bool,
) -> DbDecision {
    // Was replace requested EXPLICITLY (--replace-db), or chosen at the
    // interactive prompt? `--yes` skips the typed destruction gate ONLY for
    // the explicit-flag automation path — a user who typed "replace" at the
    // prompt must still confirm, even under --yes.
    let explicit_replace = matches!(flag, Some(ExistingDbArg::Replace));
    let replace = match flag {
        Some(ExistingDbArg::Reuse) => false,
        Some(ExistingDbArg::Replace) => true,
        None if !interactive => {
            // No explicit choice and nobody to ask: leave everything as it
            // is. Existing automation (CI harnesses, scripted installs)
            // keeps its no-data-surprises contract.
            return DbDecision::Untouched(
                "existing database left untouched (non-interactive; pass --reuse-db or --replace-db to choose)",
            );
        }
        // `--yes` answers the prompt with its default: reuse. This keeps
        // wrappers that run `install --yes` with a terminal attached (e.g.
        // package-manager post-install hooks) from blocking on the prompt,
        // and it is non-destructive by construction — replace is only
        // reachable via the explicit --replace-db flag under --yes.
        None if yes => return DbDecision::Reuse,
        None => choose(),
    };
    if !replace {
        return DbDecision::Reuse;
    }
    // Explicit --replace-db + --yes is the only path that skips the typed
    // destruction confirmation. An interactively-chosen replace always
    // requires it, regardless of --yes.
    if yes && explicit_replace {
        return DbDecision::Replace;
    }
    if !interactive {
        return DbDecision::Untouched(
            "existing database left untouched (--replace-db needs --yes when non-interactive)",
        );
    }
    if confirm() {
        DbDecision::Replace
    } else {
        DbDecision::Aborted
    }
}
