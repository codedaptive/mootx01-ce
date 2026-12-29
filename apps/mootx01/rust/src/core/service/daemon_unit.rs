//! The daemon's systemd unit text.

use super::install_encode_threads::install_encode_threads;

/// The daemon unit: runs `mootx01 serve --http auto` (§3 hunting form).
/// `vault_on` bakes MOOTX01_VAULT=1 (vault surface enabled, the default) or
/// MOOTX01_VAULT=0 (vault surface hidden, installed with --vault-off).
/// MOOTX01_VAULT and MOOTX01_ENCODE_THREADS (`install_encode_threads`) are
/// always written so the resident daemon's posture and encoder pace are
/// explicit and independent of whatever the launching shell's environment
/// happens to carry. The daemon finds its estate through the catalog in the
/// platform configuration directory; nothing about the estate travels in
/// the unit.
pub fn daemon_unit(binary_path: &str, vault_on: bool) -> String {
    let vault_val = if vault_on { "1" } else { "0" };
    let threads = install_encode_threads();
    format!(
        "[Unit]\n\
         Description=mootx01 resident daemon (ARIA MCP server + autonomic governor)\n\
         After=default.target\n\
         \n\
         [Service]\n\
         ExecStart={binary_path} serve --http auto\n\
         Restart=on-failure\n\
         RestartSec=2\n\
         Environment=MOOTX01_VAULT={vault_val}\n\
         Environment=MOOTX01_ENCODE_THREADS={threads}\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n"
    )
}

#[cfg(test)]
#[path = "daemon_unit_tests.rs"]
mod tests;
