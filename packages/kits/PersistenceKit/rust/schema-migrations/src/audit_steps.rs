pub(super) const AUDIT_DROP_PACKED_INDEXES: &str = r#"
DROP INDEX IF EXISTS "_storagekit_audit_row_hlc";
DROP INDEX IF EXISTS "_storagekit_audit_hlc";
"#;

pub(super) const AUDIT_BACKFILL_FULL_HLC_SET: &str = r#"
SET "physical_time" = ("hlc" & 0xFFFFFFFFFF),
    "logical_count" = (("hlc" >> 40) & 0xFFFF),
    "node_id" = CASE WHEN (("hlc" >> 56) & 0xFF) >= 128
                     THEN (("hlc" >> 56) & 0xFF) - 256
                     ELSE (("hlc" >> 56) & 0xFF) END
"#;

pub(super) const AUDIT_CHRONOLOGY_REPAIR_PREDICATE: &str = r#"
"physical_time" IS NULL OR "logical_count" IS NULL OR "node_id" IS NULL
OR ("physical_time" = 0 AND "logical_count" = 0 AND "node_id" = 0 AND "hlc" != 0)
"#;
