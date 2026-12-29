use std::process::Command;

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::{redact_postgres_url, RuntimeEstate};
use crate::scratch::ScratchDir;
use uuid::Uuid;

const OWNER: &str = "test-owner";
const OLDER: &str = "estate format 1.17 requires migration to 1.19; run mootx01 upgrade with the estate stopped";
const UNSTAMPED: &str = "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped";

fn sql(url: &str, statement: &str) -> String {
    let output = Command::new("psql")
        .args(["-X", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-d", url, "-c", statement])
        .output().expect("start psql");
    assert!(output.status.success(), "psql failed: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

struct Database {
    base: String,
    name: String,
    url: String,
}

impl Database {
    fn new() -> Self {
        let base = std::env::var("PERSISTENCEKIT_PG_URL").expect("make pg-up supplies PERSISTENCEKIT_PG_URL");
        let name = format!("amk_stamp_{}", Uuid::new_v4().simple());
        sql(&base, &format!("CREATE DATABASE \"{name}\""));
        let (server, database) = base.rsplit_once('/').expect("PostgreSQL URL includes a database");
        let query = database.find('?').map_or("", |i| &database[i..]);
        let url = format!("{server}/{name}{query}");
        Self { base, name, url }
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        let _ = Command::new("psql")
            .args(["-X", "-v", "ON_ERROR_STOP=1", "-d", &self.base, "-c", &format!("DROP DATABASE \"{}\" WITH (FORCE)", self.name)])
            .output();
    }
}

fn snapshot(url: &str) -> String {
    sql(url, "SELECT c.relkind, c.relname, CASE WHEN c.relkind IN ('r', 'p') THEN query_to_xml(format('SELECT row_to_json(t)::text AS value FROM %I.%I t ORDER BY 1', n.nspname, c.relname), true, false, '')::text ELSE pg_get_indexdef(c.oid) END FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'moot' AND c.relkind IN ('r', 'p', 'i') ORDER BY c.relkind, c.relname")
}

fn check(open: fn(&str) -> String, older: bool) {
    if crate::reexec::run_in_child() { return; }
    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
    let scratch = ScratchDir::new("postgres-stamp-refusal");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let db = Database::new();
    drop(EstateRegistry::new_postgres(&db.url, OWNER).unwrap());
    sql(&db.url, if older {
        "UPDATE moot.glk_estate_format SET major = 1, minor = 17 WHERE id = 'estate-format'"
    } else {
        "DELETE FROM moot.glk_estate_format WHERE id = 'estate-format'"
    });
    let before = snapshot(&db.url);
    assert!(before.contains("glk_estate_format"));
    let actual = open(&db.url);
    let after = snapshot(&db.url);
    let expected = format!("aria-mcp: cannot open PostgreSQL estate at {}: {}", redact_postgres_url(&db.url), if older { OLDER } else { UNSTAMPED });
    assert!(actual == expected && before == after, "expected refusal: {expected}\nactual refusal: {actual}\nunchanged database: {}", before == after);
}

fn serve(url: &str) -> String {
    match EstateRegistry::new_postgres(url, OWNER) {
        Ok(_) => panic!("serve unexpectedly opened the estate"),
        Err(error) => error,
    }
}

fn mount(url: &str) -> String {
    let registry = EstateRegistry::new_inmemory();
    match registry.open_mount(RuntimeEstate::Postgresql { connection_string: url.to_owned(), opening: EstateOpening::TRANSIENT }) {
        Ok(_) => panic!("mount unexpectedly opened the estate"),
        Err(error) => error,
    }
}

fn register(url: &str) -> String {
    let mut registry = EstateRegistry::new_inmemory();
    match registry.register_postgres(url, OWNER) {
        Ok(_) => panic!("register unexpectedly opened the estate"),
        Err(error) => error,
    }
}

macro_rules! cases {
    ($($name:ident: $entry:ident, $older:expr;)+) => {$(
        #[test]
        #[ignore = "live: requires a PostgreSQL server at PERSISTENCEKIT_PG_URL; run with -- --ignored under make pg-up"]
        fn $name() { check($entry, $older); }
    )+};
}

cases! {
    serve_older: serve, true;
    serve_unstamped: serve, false;
    mount_older: mount, true;
    mount_unstamped: mount, false;
    register_older: register, true;
    register_unstamped: register, false;
}
