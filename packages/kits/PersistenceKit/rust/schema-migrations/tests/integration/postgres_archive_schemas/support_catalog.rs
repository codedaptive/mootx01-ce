use persistence_kit::sql_quoting::{quote_identifier, quote_string_literal};
use super::support::*;

pub(super) fn rows(c: &mut postgres::Client, sql: &str) -> Vec<String> {
    c.query(sql, &[])
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
        .iter()
        .map(|row| (0..row.len()).map(|i| row.get::<_, String>(i)).collect::<Vec<_>>().join("|"))
        .collect()
}

pub(super) fn schema_exists(c: &mut postgres::Client, schema: &str) -> bool {
    c.query_one(
        "SELECT EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = $1)",
        &[&schema],
    )
    .expect("pg_namespace")
    .get(0)
}

pub(super) fn relation_exists(c: &mut postgres::Client, schema: &str, name: &str) -> bool {
    c.query_one(
        "SELECT EXISTS (SELECT 1 FROM pg_class r JOIN pg_namespace n ON n.oid = r.relnamespace \
         WHERE n.nspname = $1 AND r.relname = $2)",
        &[&schema, &name],
    )
    .expect("pg_class")
    .get(0)
}

pub(super) fn relations_in(c: &mut postgres::Client, schema: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = c
        .query(
            "SELECT r.relname::text, r.relkind::text FROM pg_class r \
             JOIN pg_namespace n ON n.oid = r.relnamespace \
             WHERE n.nspname = $1 AND r.relkind::text IN ('r','p','v','m','S','f','i','I')",
            &[&schema],
        )
        .expect("pg_class")
        .iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    out.sort();
    out
}

pub(super) fn archived_name(c: &mut postgres::Client, schema: &str, name: &str) -> String {
    let dotted = format!("{schema}.{name}");
    c.query_one("SELECT 'a_' || md5($1)", &[&dotted]).expect("md5").get(0)
}

pub(super) fn manifest_rows(c: &mut postgres::Client) -> Vec<String> {
    rows(
        c,
        &format!(
            "SELECT \"source_schema\", \"source_name\", \"archived_name\", \"relkind\" FROM {}.{} \
             ORDER BY \"archived_name\" COLLATE \"C\"",
            quote_identifier(ARCHIVE_SCHEMA_NAME),
            quote_identifier(ARCHIVE_MANIFEST_TABLE_NAME),
        ),
    )
}

pub(super) fn in_archive(name: &str) -> String {
    format!("{}.{}", quote_identifier(ARCHIVE_SCHEMA_NAME), quote_identifier(name))
}

pub(super) fn create_items(c: &mut postgres::Client, schema: &str, labels: &[&str]) {
    let s = quote_identifier(schema);
    run(c, &format!("CREATE SCHEMA {s}"));
    run(c, &format!("CREATE TABLE {s}.\"items\" (\"label\" TEXT PRIMARY KEY, \"n\" BIGINT NOT NULL)"));
    for (i, label) in labels.iter().enumerate() {
        run(
            c,
            &format!(
                "INSERT INTO {s}.\"items\" (\"label\", \"n\") VALUES ({}, {})",
                quote_string_literal(label),
                i + 1
            ),
        );
    }
}
