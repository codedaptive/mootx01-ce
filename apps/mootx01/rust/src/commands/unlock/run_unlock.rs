//! commands/unlock/run_unlock.rs — `run_unlock`, the `mootx01 unlock <private|secret>` entry point.

use crate::core::unlock_authority;
use aria_mcp::sensitivity_grant_ledger::SensitivityTier;
use std::path::Path;

/// Run `mootx01 unlock private|secret`.
///
/// `tier_str` must be one of: `"private"`, `"restricted"` (internal alias),
/// or `"secret"`. Any other value is a programming error; the parser (cli/parse_unlock.rs)
/// rejects unrecognised tier names before this function is called.
///
/// `data_dir` is the mootx01 data directory used to locate both the
/// sensitivity-hashes sidecar and the daemon port file.
///
/// Returns the exit code: 0 on success, non-zero on failure.
pub fn run_unlock(tier_str: &str, data_dir: &Path) -> i32 {
    let tier = match tier_str {
        "private" | "restricted" => SensitivityTier::Restricted,
        "secret" => SensitivityTier::Secret,
        _ => {
            // Belt-and-suspenders: the parser already validated this.
            eprintln!("mootx01 unlock: unknown tier '{}'. Use 'private' or 'secret'.", tier_str);
            return 64; // EX_USAGE
        }
    };

    match unlock_authority::authenticate_and_grant(tier, data_dir) {
        unlock_authority::UnlockOutcome::Granted { expires_at_iso } => {
            let label = if tier_str == "secret" { "secret" } else { "private (restricted)" };
            println!("mootx01 unlock: {} tier granted, expires {}.", label, expires_at_iso);
            0
        }
        unlock_authority::UnlockOutcome::WrongPassword => {
            eprintln!("mootx01 unlock: incorrect password.");
            1
        }
        unlock_authority::UnlockOutcome::NotConfigured(tier) => {
            // Passwords are per install (one sidecar in the configuration
            // directory), so the message names the install, not an estate.
            let word = crate::core::sensitivity_hashes::tier_word(tier);
            eprintln!(
                "mootx01 unlock: no {word}-tier password is set for this install, so the tier is sealed.\n\
                 Run `mootx01 db set-password {word}` to set one."
            );
            1
        }
        unlock_authority::UnlockOutcome::Corrupt(msg) => {
            eprintln!(
                "mootx01 unlock: {msg}. Nothing was granted and the file was left as it is."
            );
            1
        }
        unlock_authority::UnlockOutcome::DaemonError(msg) => {
            eprintln!("mootx01 unlock: daemon error — {}.", msg);
            eprintln!("Ensure `mootx01 serve --http auto` is running before using unlock.");
            1
        }
        unlock_authority::UnlockOutcome::IoError(msg) => {
            eprintln!("mootx01 unlock: I/O error — {}.", msg);
            1
        }
    }
}
