pub const AUDIT_PACKED_LAYOUT_PROBE: &str = r#"SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = '_storagekit_audit' AND column_name = 'hlc_packed'"#;
