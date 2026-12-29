//! `effective_sslmode`: the connection string and TLS choice under the no-downgrade rule.

use super::{PostgresTlsMode, SslModeRank};

/// Parse the raw `sslmode=` value from a postgres connection string.
///
/// Handles both URL form (`postgres://host/db?sslmode=require`) and DSN
/// form (`host=localhost sslmode=require`). Returns `None` when no
/// `sslmode=` parameter is present.
fn dsn_sslmode_str(conn_str: &str) -> Option<&str> {
    let pos = conn_str.find("sslmode=")?;
    let value_start = pos + "sslmode=".len();
    // URL params are delimited by '&'; DSN key-value pairs by whitespace.
    let is_url =
        conn_str.starts_with("postgres://") || conn_str.starts_with("postgresql://");
    let separator = if is_url { '&' } else { ' ' };
    let value_end = conn_str[value_start..]
        .find(separator)
        .map(|i| value_start + i)
        .unwrap_or(conn_str.len());
    Some(&conn_str[value_start..value_end])
}

/// Compute the effective sslmode for a connection, honouring the operator's
/// DSN as a security floor.
///
/// # No-downgrade rule
///
/// The effective sslmode is `max(env_mode_rank, dsn_sslmode_rank)`. The
/// env var may **raise** security above the DSN but must never **lower**
/// what the operator explicitly specified. A DSN with `sslmode=require`
/// must remain at `require` even when the env var defaults to `prefer`.
///
/// # Unrecognised DSN values
///
/// If the DSN contains a `sslmode=` value that is not in the known ranking
/// (e.g. a future libpq value, or a typo), the DSN string is returned
/// **verbatim** and a TLS connector is mandated. We must never overwrite an
/// unrecognised value that may be stronger than anything we understand.
///
/// # Returns
///
/// `(effective_conn_str, use_tls)` where:
/// - `effective_conn_str`: the connection string to pass to `Client::connect`.
///   Either the original string (DSN already at or above env rank, or
///   unrecognised DSN value) or a rewritten version with the env rank's
///   `sslmode=` substituted in.
/// - `use_tls`: `true` when `effective sslmode != disable`, meaning
///   `Pool::open_connection` must supply a `MakeTlsConnector`. `false` only
///   when the effective mode is `disable` (use `NoTls` — plaintext).
pub fn effective_sslmode(conn_str: &str, env_mode: PostgresTlsMode) -> (String, bool) {
    let env_rank = SslModeRank::from_tls_mode(env_mode);

    match dsn_sslmode_str(conn_str) {
        None => {
            // No sslmode in the DSN — apply the env mode directly by
            // appending sslmode= to the connection string.
            let written = set_sslmode_in_str(conn_str, env_rank.as_str());
            (written, env_rank.uses_tls())
        }
        Some(dsn_val) => {
            match SslModeRank::from_str(dsn_val) {
                None => {
                    // Unrecognised DSN sslmode value. Preserve verbatim and
                    // mandate TLS — we must not overwrite a value that may be
                    // stronger than anything in our ranking.
                    (conn_str.to_string(), true)
                }
                Some(dsn_rank) => {
                    if dsn_rank >= env_rank {
                        // DSN already specifies an equal or stronger mode —
                        // leave the connection string unchanged so the exact
                        // operator-specified value is preserved.
                        (conn_str.to_string(), dsn_rank.uses_tls())
                    } else {
                        // Env is stronger — raise the DSN to the env rank.
                        // This is the only case where we overwrite the DSN's
                        // sslmode: we are always upgrading, never downgrading.
                        let written = set_sslmode_in_str(conn_str, env_rank.as_str());
                        (written, env_rank.uses_tls())
                    }
                }
            }
        }
    }
}

/// Replace or append `sslmode=<mode>` in a postgres connection string.
///
/// Handles both URL form (`postgres://host/db?sslmode=X`) and DSN form
/// (`host=localhost sslmode=X`). If `sslmode=` is already present, the
/// existing value is replaced; otherwise the parameter is appended.
///
/// # Note
///
/// This function is called **only** when we have already determined that
/// the mode should be written (either because there was no existing sslmode,
/// or because we are raising the mode above the DSN's current value).
/// It is never called to downgrade.
fn set_sslmode_in_str(conn_str: &str, mode: &str) -> String {
    let is_url =
        conn_str.starts_with("postgres://") || conn_str.starts_with("postgresql://");
    let separator = if is_url { '&' } else { ' ' };

    // Replace an existing sslmode= value if present.
    if let Some(pos) = conn_str.find("sslmode=") {
        let value_start = pos + "sslmode=".len();
        let value_end = conn_str[value_start..]
            .find(separator)
            .map(|i| value_start + i)
            .unwrap_or(conn_str.len());
        return format!("{}sslmode={}{}", &conn_str[..pos], mode, &conn_str[value_end..]);
    }

    // No existing sslmode — append it using the appropriate separator.
    if is_url {
        if conn_str.contains('?') {
            format!("{}&sslmode={}", conn_str, mode)
        } else {
            format!("{}?sslmode={}", conn_str, mode)
        }
    } else {
        format!("{} sslmode={}", conn_str, mode)
    }
}
