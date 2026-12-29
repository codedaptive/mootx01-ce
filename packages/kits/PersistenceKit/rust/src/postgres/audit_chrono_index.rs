pub const AUDIT_CHRONO_INDEX: &str = r#"CREATE INDEX IF NOT EXISTS "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")"#;
