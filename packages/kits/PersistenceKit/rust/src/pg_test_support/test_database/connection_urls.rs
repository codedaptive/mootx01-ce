//! The guard's admin connection and the URL rewrite that names its database.

use crate::pg_test_support::PG_URL_ENV;

/// A plaintext client for the guard's own DDL. The scratch servers the
/// suites run against are loopback; a server that demands TLS fails here
/// loudly rather than silently.
pub(super) fn connect(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls)
        .unwrap_or_else(|e| panic!("connect to {PG_URL_ENV} server: {e}"))
}

/// `url` with its database name replaced by `database`.
///
/// URL form (`postgres://user:pw@host:port/db?query`): the path segment after
/// the authority is replaced, everything else is kept. Key-value form
/// (`host=... dbname=...`): the `dbname` pair is replaced, or appended when
/// absent.
pub(super) fn with_database(url: &str, database: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let rest_start = scheme_end + 3;
        let rest = &url[rest_start..];
        // The authority ends at the first '/' or '?' (userinfo with a literal
        // '/' would be percent-encoded in a valid URL).
        let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let query = rest[authority_end..].find('?').map(|q| &rest[authority_end + q..]).unwrap_or("");
        return format!("{}{}/{}{}", &url[..rest_start], authority, database, query);
    }
    let mut pairs: Vec<String> = Vec::new();
    let mut replaced = false;
    for part in url.split_whitespace() {
        if part.starts_with("dbname=") {
            pairs.push(format!("dbname={database}"));
            replaced = true;
        } else {
            pairs.push(part.to_string());
        }
    }
    if !replaced {
        pairs.push(format!("dbname={database}"));
    }
    pairs.join(" ")
}
