//! The `psql` runner, the database-URL rewrite and `FreshDatabase`, the throwaway database.

use super::*;

// ---------------------------------------------------------------------------
// psql helpers (the pattern of apps/mootx01's upgrade_postgres_tests)
// ---------------------------------------------------------------------------

/// Runs one statement through `psql` and returns its tuples, unaligned and
/// without headers. `ON_ERROR_STOP` makes a failing statement fail the test.
pub(super) fn psql(url: &str, sql: &str) -> String {
    let output = Command::new("psql")
        .args(["-d", url, "-X", "-q", "-t", "-A", "-v", "ON_ERROR_STOP=1", "-c", sql])
        .stdin(Stdio::null())
        .output()
        .expect("run psql: the PostgreSQL client tools must be on PATH");
    assert!(
        output.status.success(),
        "psql failed for `{sql}`:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim_end_matches('\n').to_string()
}

/// `postgres://` URL with its database replaced; the admin URL is the URI form
/// `make pg-up` writes.
fn database_url(admin: &str, database: &str) -> String {
    let scheme_end = admin.find("://").expect("PERSISTENCEKIT_PG_URL is a postgres:// URL");
    let rest_start = scheme_end + 3;
    let rest = &admin[rest_start..];
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let query = rest[authority_end..]
        .find('?')
        .map(|q| &rest[authority_end + q..])
        .unwrap_or("");
    format!("{}{}/{}{}", &admin[..rest_start], &rest[..authority_end], database, query)
}

/// A throwaway database: one PostgreSQL database is one estate.
pub(crate) struct FreshDatabase {
    admin_url: String,
    name: String,
    pub(crate) url: String,
}

impl FreshDatabase {
    pub(crate) fn new(admin_url: &str) -> FreshDatabase {
        let name = format!("moot_synapse_pg_{}", Uuid::new_v4().simple());
        psql(admin_url, &format!("CREATE DATABASE \"{name}\""));
        let url = database_url(admin_url, &name);
        FreshDatabase { admin_url: admin_url.to_string(), name, url }
    }
}

impl Drop for FreshDatabase {
    /// Best effort: `WITH (FORCE)` ends any connection still open, and a
    /// failure here never masks the test's own result.
    fn drop(&mut self) {
        let _ = Command::new("psql")
            .args([
                "-d",
                &self.admin_url,
                "-X",
                "-q",
                "-c",
                &format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.name),
            ])
            .stdin(Stdio::null())
            .output();
    }
}
