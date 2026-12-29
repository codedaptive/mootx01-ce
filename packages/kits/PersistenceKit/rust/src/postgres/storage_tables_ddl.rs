pub const BLOB_TABLE: &str = r#"CREATE TABLE IF NOT EXISTS "_storagekit_blobs" (
  "key" TEXT PRIMARY KEY NOT NULL,
  "bytes" BYTEA NOT NULL
)"#;

pub(super) const REJECT_MUTATION_BODY: &str = r#"
BEGIN
  RAISE EXCEPTION 'table % is append-only', TG_TABLE_NAME;
END;
"#;

pub(super) static REJECT_MUTATION_FN: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        r#"CREATE OR REPLACE FUNCTION "_storagekit_reject_mutation"()
RETURNS trigger AS $${REJECT_MUTATION_BODY}$$ LANGUAGE plpgsql"#
    )
});
