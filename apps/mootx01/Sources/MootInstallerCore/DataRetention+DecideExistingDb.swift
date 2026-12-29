// DataRetention+DecideExistingDb.swift
//
// Install: the existing-database decision over flags and prompt closures.

import Foundation

extension DataRetention {
    /// Resolve the flag/prompt matrix for an existing database on install.
    ///
    /// - `flag`        — explicit `--reuse-db` / `--replace-db`.
    /// - `yes`         — `--yes` answers the reuse-or-replace prompt with its
    ///                   default (reuse, non-destructive) instead of asking,
    ///                   and skips the typed destruction confirmation — but
    ///                   only when the choice itself was explicit
    ///                   (`--replace-db`). Under `--yes` with no explicit
    ///                   flag, replace is unreachable.
    /// - `interactive` — stdin is a terminal.
    /// - `choose`      — interactive reuse-or-replace prompt; true = replace.
    /// - `confirm`     — the typed-'yes' destruction gate for replace.
    public static func decideExistingDb(
        flag: ExistingDbChoice?,
        yes: Bool,
        interactive: Bool,
        choose: () -> Bool,
        confirm: () -> Bool
    ) -> DbDecision {
        // Was replace requested EXPLICITLY (--replace-db), or chosen at the
        // interactive prompt? `--yes` skips the typed destruction gate ONLY
        // for the explicit-flag automation path — a user who typed "replace"
        // at the prompt must still confirm, even under --yes.
        let explicitReplace = (flag == .replace)
        let replace: Bool
        switch flag {
        case .reuse:
            replace = false
        case .replace:
            replace = true
        case nil:
            guard interactive else {
                // No explicit choice and nobody to ask: leave everything as
                // it is. Existing automation (CI harnesses, scripted
                // installs) keeps its no-data-surprises contract.
                return .untouched(
                    "existing database left untouched (non-interactive; pass --reuse-db or --replace-db to choose)")
            }
            // `--yes` answers the prompt with its default: reuse. This keeps
            // wrappers that run `install --yes` with a terminal attached
            // (e.g. package-manager post-install hooks) from blocking on the
            // prompt, and it is non-destructive by construction — replace is
            // only reachable via the explicit --replace-db flag under --yes.
            if yes { return .reuse }
            replace = choose()
        }
        if !replace {
            return .reuse
        }
        // Explicit --replace-db + --yes is the only path that skips the typed
        // destruction confirmation. An interactively-chosen replace always
        // requires it, regardless of --yes.
        if yes && explicitReplace {
            return .replace
        }
        guard interactive else {
            return .untouched("existing database left untouched (--replace-db needs --yes when non-interactive)")
        }
        return confirm() ? .replace : .aborted
    }
}
