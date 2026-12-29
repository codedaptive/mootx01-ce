use super::*;

pub const MIGRATIONS_TABLE: &str = r#"CREATE TABLE IF NOT EXISTS "_storagekit_migrations" (
  "kit_id" TEXT NOT NULL,
  "version" INTEGER NOT NULL,
  "applied_at" TEXT NOT NULL,
  PRIMARY KEY ("kit_id")
)"#;

pub const BLOB_TABLE: &str = r#"CREATE TABLE IF NOT EXISTS "_storagekit_blobs" (
  "key" TEXT PRIMARY KEY NOT NULL,
  "bytes" BLOB NOT NULL
)"#;
