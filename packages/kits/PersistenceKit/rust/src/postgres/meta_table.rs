pub const META_TABLE: &str = r#"CREATE TABLE IF NOT EXISTS "_storagekit_meta" (
  "key" TEXT PRIMARY KEY,
  "value" TEXT NOT NULL
)"#;
