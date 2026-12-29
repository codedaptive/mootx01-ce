//! Builds the packed audit layout the ladder converts.

use persistence_kit::AuditEvent;
use substrate_types::hlc::HLC;

/// `HLC.packed`'s layout in both ports: node byte << 56 | logical << 40 |
/// the low 40 bits of physical time.
pub(super) fn packed(h: &HLC) -> i64 {
    (((h.node_id as u8 as u64) << 56) | ((h.logical_count as u16 as u64) << 40) | (h.physical_time as u64 & 0xFF_FFFF_FFFF)) as i64
}

/// The legacy audit table (`hlc_packed`, superseded by ruling R-35), in the estate
/// schema, holding one row for `event`. Without `with_reason` it has no `reason` column.
pub(crate) fn make_packed_layout(client: &mut postgres::Client, event: &AuditEvent) {
    make_packed_layout_with(client, event, true)
}

pub(super) fn make_packed_layout_with(c: &mut postgres::Client, event: &AuditEvent, with_reason: bool) {
    c.batch_execute(
        r#"CREATE SCHEMA IF NOT EXISTS "moot";
           CREATE TABLE "moot"."_storagekit_audit" (
             "event_id" UUID NOT NULL,
             "hlc_packed" BIGINT NOT NULL,
             "estate_uuid" UUID NOT NULL,
             "row_id" UUID NOT NULL,
             "verb" TEXT NOT NULL,
             "before_adj" BIGINT,
             "before_op" BIGINT,
             "before_prov" BIGINT,
             "after_adj" BIGINT NOT NULL,
             "after_op" BIGINT NOT NULL,
             "after_prov" BIGINT NOT NULL,
             "before_udc" BIGINT,
             "before_qid" BIGINT,
             "after_udc" BIGINT NOT NULL,
             "after_qid" BIGINT NOT NULL,
             "actor" TEXT NOT NULL,
             PRIMARY KEY ("event_id", "hlc_packed")
           );
           CREATE INDEX "idx_audit_row_id" ON "moot"."_storagekit_audit" ("row_id");
           CREATE INDEX "idx_audit_hlc" ON "moot"."_storagekit_audit" ("hlc_packed");"#,
    )
    .expect("create packed-layout audit table");
    if !with_reason {
        c.execute(
            r#"INSERT INTO "moot"."_storagekit_audit" VALUES
               ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)"#,
            &[
                &event.event_id,
                &packed(&event.hlc),
                &event.estate_uuid,
                &event.row_id,
                &event.verb,
                &event.before_adjective,
                &event.before_operational,
                &event.before_provenance,
                &event.after_adjective,
                &event.after_operational,
                &event.after_provenance,
                &event.before_lattice_anchor.map(|v| v as i64),
                &event.before_lattice_qid.map(|v| v as i64),
                &(event.after_lattice_anchor as i64),
                &(event.after_lattice_qid as i64),
                &event.actor,
            ],
        )
        .expect("insert packed-layout row without the reason column");
        return;
    }
    c.batch_execute(r#"ALTER TABLE "moot"."_storagekit_audit" ADD COLUMN "reason" TEXT"#).unwrap();
    c.execute(
        r#"INSERT INTO "moot"."_storagekit_audit" VALUES
           ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)"#,
        &[
            &event.event_id,
            &packed(&event.hlc),
            &event.estate_uuid,
            &event.row_id,
            &event.verb,
            &event.before_adjective,
            &event.before_operational,
            &event.before_provenance,
            &event.after_adjective,
            &event.after_operational,
            &event.after_provenance,
            &event.before_lattice_anchor.map(|v| v as i64),
            &event.before_lattice_qid.map(|v| v as i64),
            &(event.after_lattice_anchor as i64),
            &(event.after_lattice_qid as i64),
            &event.actor,
            &event.reason,
        ],
    )
    .expect("insert packed-layout row");
}
