// codechi:test zit
//! effective_sslmode: the DSN sslmode is the floor, the env var may only raise it.

use super::support_dsn::*;

// ─────────────────────────────────────────────────────────────────
// effective_sslmode no-downgrade guarantee
//
// These are pure-function tests on effective_sslmode + SslModeRank. No live
// server is required. Each test verifies one scenario from the security truth
// table: the effective sslmode is max(env_rank, dsn_rank) and the DSN is
// always the security floor — the env var may only raise, never lower.
// ─────────────────────────────────────────────────────────────────

/// env=absent(Prefer) + DSN URL has sslmode=require → effective stays `require`.
#[test]
fn tls_no_downgrade_dsn_require_url_form_preserved() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app?sslmode=require";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(
        extract_sslmode(&out),
        Some("require"),
        "DSN sslmode=require must not be downgraded to prefer by env=Prefer"
    );
    assert!(use_tls, "sslmode=require must select a TLS connector");
}

/// env=absent(Prefer) + DSN key-value form has sslmode=require → preserved.
/// DSN form uses space-delimited key=value pairs (not URL query params).
#[test]
fn tls_no_downgrade_dsn_require_dsn_form_preserved() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "host=db.example dbname=app sslmode=require";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(
        extract_sslmode(&out),
        Some("require"),
        "DSN-form sslmode=require must not be downgraded to prefer by env=Prefer"
    );
    assert!(use_tls, "sslmode=require must select a TLS connector");
}

/// env=absent(Prefer) + DSN has sslmode=verify-full → preserved verbatim.
/// verify-full ranks higher than require; env=Prefer must not lower it.
#[test]
fn tls_no_downgrade_dsn_verify_full_preserved() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app?sslmode=verify-full";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    // The string must be returned unchanged — verify-full is already above Prefer.
    assert_eq!(&out, dsn, "verify-full DSN must be returned verbatim");
    assert_eq!(
        extract_sslmode(&out),
        Some("verify-full"),
        "sslmode=verify-full must survive env=Prefer"
    );
    assert!(use_tls, "verify-full must select a TLS connector");
}

/// env=Require + DSN has sslmode=prefer → raised to `require`.
/// The env var is stronger; the connection string must be rewritten upward.
#[test]
fn tls_env_require_raises_dsn_prefer() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app?sslmode=prefer";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Require);

    assert_eq!(
        extract_sslmode(&out),
        Some("require"),
        "env=Require must raise DSN sslmode=prefer to require"
    );
    assert!(use_tls, "require must select a TLS connector");
}

/// env=Disable + DSN has sslmode=require → effective keeps `require` and
/// mandates a TLS connector. This closes the case where env=Disable would
/// have produced a plaintext (NoTls) connection despite the DSN demanding TLS.
#[test]
fn tls_env_disable_does_not_override_dsn_require() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app?sslmode=require";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Disable);

    assert_eq!(
        extract_sslmode(&out),
        Some("require"),
        "env=Disable must not overwrite DSN sslmode=require with disable"
    );
    // The TLS connector must be selected (use_tls=true) — the DSN mandates TLS.
    assert!(
        use_tls,
        "env=Disable + DSN sslmode=require must select TLS connector, not NoTls"
    );
}

/// env=Prefer + no DSN sslmode, URL form (no existing query params)
/// → appends sslmode=prefer with '?' separator.
#[test]
fn tls_no_dsn_sslmode_url_no_params_appends_prefer() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(
        extract_sslmode(&out),
        Some("prefer"),
        "no existing sslmode + env=Prefer must append sslmode=prefer"
    );
    assert!(out.contains("?sslmode="), "URL with no query params must use '?' separator");
    assert!(use_tls, "prefer must select a TLS connector");
}

/// env=Prefer + no DSN sslmode, URL form WITH existing query params
/// → appends sslmode=prefer with '&' separator.
#[test]
fn tls_no_dsn_sslmode_url_with_params_appends_prefer() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app?connect_timeout=10";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(extract_sslmode(&out), Some("prefer"));
    assert!(
        out.contains("&sslmode="),
        "URL with existing params must use '&' separator for sslmode"
    );
    assert!(use_tls);
}

/// env=Prefer + no DSN sslmode, DSN key-value form
/// → appends sslmode=prefer with space separator.
#[test]
fn tls_no_dsn_sslmode_dsn_form_appends_prefer() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "host=db.example dbname=app";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(extract_sslmode(&out), Some("prefer"));
    assert!(
        out.starts_with("host=db.example dbname=app sslmode=prefer"),
        "DSN form must append ' sslmode=prefer'"
    );
    assert!(use_tls);
}

/// env=Require + no DSN sslmode → appends sslmode=require.
#[test]
fn tls_no_dsn_sslmode_env_require_appends_require() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://db.example/app";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Require);

    assert_eq!(extract_sslmode(&out), Some("require"));
    assert!(use_tls);
}

/// env=Disable + no DSN sslmode → appends sslmode=disable and uses NoTls
/// (use_tls=false). This is the only case where a plaintext connection
/// is legitimate — the operator explicitly chose disable AND the DSN has
/// no sslmode floor to override it.
#[test]
fn tls_env_disable_no_dsn_sslmode_is_plaintext() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    let dsn = "postgres://loopback/local";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Disable);

    assert_eq!(extract_sslmode(&out), Some("disable"));
    assert!(
        !use_tls,
        "env=Disable + no DSN sslmode must produce use_tls=false (NoTls connector)"
    );
}

/// SslModeRank ordering: disable < allow < prefer < require < verify-ca < verify-full.
/// Tests that the derived Ord is the security ordering we depend on.
#[test]
fn ssl_mode_rank_ordering() {
    use persistence_kit::postgres_tls::SslModeRank;

    assert!(SslModeRank::Disable < SslModeRank::Allow);
    assert!(SslModeRank::Allow < SslModeRank::Prefer);
    assert!(SslModeRank::Prefer < SslModeRank::Require);
    assert!(SslModeRank::Require < SslModeRank::VerifyCa);
    assert!(SslModeRank::VerifyCa < SslModeRank::VerifyFull);
}

/// SslModeRank::from_str and as_str are inverses for all six known values.
#[test]
fn ssl_mode_rank_round_trips() {
    use persistence_kit::postgres_tls::SslModeRank;

    for (s, rank) in &[
        ("disable", SslModeRank::Disable),
        ("allow", SslModeRank::Allow),
        ("prefer", SslModeRank::Prefer),
        ("require", SslModeRank::Require),
        ("verify-ca", SslModeRank::VerifyCa),
        ("verify-full", SslModeRank::VerifyFull),
    ] {
        assert_eq!(SslModeRank::from_str(s), Some(*rank), "from_str({s:?}) failed");
        assert_eq!(rank.as_str(), *s, "as_str() for {rank:?} failed");
    }
    assert_eq!(SslModeRank::from_str("unknown_value"), None);
}

/// An unrecognised DSN sslmode value (e.g. a future libpq value) must be
/// preserved verbatim and must force use_tls=true. We must never overwrite
/// an unknown value that may be stronger than anything in our ranking.
#[test]
fn tls_unrecognised_dsn_sslmode_preserved_verbatim() {
    use persistence_kit::postgres_tls::{effective_sslmode, PostgresTlsMode};

    // "scram-verify-full" is a hypothetical future libpq sslmode value.
    let dsn = "postgres://db.example/app?sslmode=scram-verify-full";
    let (out, use_tls) = effective_sslmode(dsn, PostgresTlsMode::Prefer);

    assert_eq!(&out, dsn, "unrecognised sslmode must be returned verbatim");
    assert!(
        use_tls,
        "unrecognised sslmode must mandate a TLS connector (conservative)"
    );
}
