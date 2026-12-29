-- historical_flat_fixtures.sql
--
-- Source of the shared historical audit-chronology fixtures (S-152, pk-historical-fixtures-shared).
-- Each section that starts with "-- @variant NAME" builds one plaintext SQLite file,
-- Tests/Conformance/historical_<lowercase NAME>.flat.sqlite ("flat" = not encrypted). The generator is
-- rust/tests/historical_fixtures.rs, test generate_historical_flat_fixtures; provenance is
-- Tests/Conformance/historical_fixtures.provenance.txt.
--
-- Every section runs with double-quoted strings ON, on the linked SQLCipher engine, through a
-- routed connection that the generator switches to DQS on after opening. That is the historical
-- shape: an index that names a column the table does not have yet resolves the name as a string
-- literal and holds that literal in every entry. Production connections are DQS off (S-44); the
-- consumer tests copy a fixture and open the copy with the production open.
--
-- Packed hlc expressions use HLC::packed: node in the top byte (bit 56), logical count in bits
-- 40..55, physical time in bits 0..39 (the value is masked, so a physical time at or above 2^40
-- keeps only its low 40 bits, as the Swift and Rust builders stored it). Row and event IDs are
-- fixed, so the fixture bytes are reproducible: row_id = 0000000V-0000-4000-8000-00000000000R and
-- event_id = 0000000V-0000-4000-9000-00000000e00R (lowercase, the uuid crate's form), where V is the variant number in hex and R is the
-- row role. Each section lists its roles in order.
--
-- Variant map (builder the section replaces; what the consumer test still does after copying):
--   1 HIST_SWIFT      Swift buildHistoricalEstate. Full end state, 5 rows.           Nothing after copy.
--   2 HIST_RUST       Rust historical_estate. Full end state, 6 rows.                 Nothing after copy.
--   3 SENTINEL        Swift buildNonIntegerPackedEstate. Pre-state, 1 sentinel.       Damaged row inserted per literal, production DQS-off.
--   4 SENTINEL_ZERO   Swift buildRefusalEstate. Pre-state, 1 zero row.                NULL-packed row inserted per shape, production DQS-off.
--   5 STALE_ROW       Swift buildSingleStaleIndexEstate(.rowChrono). Full, 2 rows.    Nothing after copy.
--   6 STALE_CHRONO    Swift buildSingleStaleIndexEstate(.chrono). Full, 2 rows.       Nothing after copy.
--   7 OLD_SHAPE       Rust dqs_off_tests old_shape_audit_table_*. Full, 2 rows, no split columns.  Nothing after copy.
--   8 SENTINEL_RUST   Rust refused_packed_estate and null_packed_source_refused_*. Pre-state, 1 sentinel.  Refused rows inserted per case, production DQS-off; the complete-tuple test inserts its three intact rows.
--   9 STALE_ROW_RUST  Rust one_stale_index_reports_only_that_index. Full, 3 rows.   Nothing after copy.
--
-- Do not edit a section to change a vector. A new variant needs a new section, its provenance
-- entry and a regenerated file. Regenerate with the make command in the provenance file.

-- @variant HIST_SWIFT
-- Swift buildHistoricalEstate. Roles: R1 zeroPacked (packed 0, no split columns: stays (0,0,0));
-- R2 missedFirst (1e12,3,7), R3 missedSecond (42,1,2): both written before the columns, so they are missed
-- zero sentinels; R4 physicalZero (0,2,1) and R5 fullWidth (1.7e15,7,3): written after the columns.
-- Estate text is the Swift estateText; verb 'insert'.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000001-0000-4000-9000-00000000e001', 0, '00000000-0000-0000-0000-00000000E57A', '00000001-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000001-0000-4000-9000-00000000e002', (1000000000000 | (3 << 40) | (7 << 56)), '00000000-0000-0000-0000-00000000E57A', '00000001-0000-4000-8000-000000000002', 'insert', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000001-0000-4000-9000-00000000e003', (42 | (1 << 40) | (2 << 56)), '00000000-0000-0000-0000-00000000E57A', '00000001-0000-4000-8000-000000000003', 'insert', 0, 0, 0, 0, 0, 'tester');
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor", "physical_time", "logical_count", "node_id")
  VALUES ('00000001-0000-4000-9000-00000000e004', ((2 << 40) | (1 << 56)), '00000000-0000-0000-0000-00000000E57A', '00000001-0000-4000-8000-000000000004', 'insert', 0, 0, 0, 0, 0, 'tester', 0, 2, 1);
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor", "physical_time", "logical_count", "node_id")
  VALUES ('00000001-0000-4000-9000-00000000e005', ((1700000000000000 & 0xFFFFFFFFFF) | (7 << 40) | (3 << 56)), '00000000-0000-0000-0000-00000000E57A', '00000001-0000-4000-8000-000000000005', 'insert', 0, 0, 0, 0, 0, 'tester', 1700000000000000, 7, 3);

-- @variant HIST_RUST
-- Rust historical_estate. Roles: R1 (1e9,0,1), R2 (1e9+1,2,-1), R3 (0,4,0): written before the
-- columns, so they are missed zero sentinels; R4 (1790000000000,7,1), R5 (0,65535,127), R6 (0,0,0): written after
-- the columns. Estate text is the nil UUID; verb 'capture'. Index creation order: chrono, then row chrono.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e001', ((1 << 56) | 1000000000), '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000001', 'capture', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e002', ((-1 << 56) | (2 << 40) | 1000000001), '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000002', 'capture', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e003', (4 << 40), '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000003', 'capture', 0, 0, 0, 0, 0, 'tester');
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e004', ((1 << 56) | (7 << 40) | (1790000000000 & 0xFFFFFFFFFF)), 1790000000000, 7, 1, '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000004', 'capture', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e005', ((127 << 56) | (65535 << 40)), 0, 65535, 127, '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000005', 'capture', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000002-0000-4000-9000-00000000e006', 0, 0, 0, 0, '00000000-0000-0000-0000-000000000000', '00000002-0000-4000-8000-000000000006', 'capture', 0, 0, 0, 0, 0, 'tester');

-- @variant SENTINEL
-- Swift buildNonIntegerPackedEstate, before the damaged row. Role: R1 sentinel, packed (1e12,3,7),
-- written before the columns, so both chronological indexes hold its literal names. The columns are
-- added nullable with DEFAULT 0 (Swift addChronoColumns with " DEFAULT 0"). The test inserts the damaged row.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000003-0000-4000-9000-00000000e001', (1000000000000 | (3 << 40) | (7 << 56)), '00000000-0000-0000-0000-00000000E57A', '00000003-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'tester');
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER DEFAULT 0;

-- @variant SENTINEL_ZERO
-- Swift buildRefusalEstate, before the NULL-packed row. Role: R1, packed 0, no split columns,
-- written before the columns, so both indexes hold its literal names. The columns are added nullable
-- with DEFAULT 0. The test inserts the NULL-packed row (completeTuple [5,5,5] or nullTuple [NULL,NULL,NULL]).
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000004-0000-4000-9000-00000000e001', 0, '00000000-0000-0000-0000-00000000E57A', '00000004-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'tester');
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER DEFAULT 0;

-- @variant STALE_ROW
-- Swift buildSingleStaleIndexEstate(.rowChrono). The row index is stale: built before the columns, with
-- two packed-zero rows (R1, R2) that are intact at (0,0,0) and hold literal entries. The columns are added
-- NOT NULL DEFAULT 0. The chronological index is built after the columns and agrees with the table.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000005-0000-4000-9000-00000000e001', 0, '00000000-0000-0000-0000-00000000E57A', '00000005-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000005-0000-4000-9000-00000000e002', 0, '00000000-0000-0000-0000-00000000E57A', '00000005-0000-4000-8000-000000000002', 'insert', 0, 0, 0, 0, 0, 'tester');
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");

-- @variant STALE_CHRONO
-- Swift buildSingleStaleIndexEstate(.chrono). The chronological index is stale (built before the columns);
-- the row index is built after the columns. Otherwise identical to STALE_ROW: roles R1, R2 are packed zero.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000006-0000-4000-9000-00000000e001', 0, '00000000-0000-0000-0000-00000000E57A', '00000006-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000006-0000-4000-9000-00000000e002', 0, '00000000-0000-0000-0000-00000000E57A', '00000006-0000-4000-8000-000000000002', 'insert', 0, 0, 0, 0, 0, 'tester');
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");

-- @variant OLD_SHAPE
-- OLD_SHAPE vector: the audit table has no split columns. Its two packed indexes use the Swift DDL,
-- and both chronological indexes are created while the split columns are absent.
-- Packed HLC tuples: e0 (1e12,3,7) and e1 (42,1,2). Both rows use row_id 'row-1' and estate 'estate'.
-- This is the real S-72 DDL in its pre-column state, used by the S-152 premise.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('e0', ((7 << 56) | (3 << 40) | 1000000000000), 'estate', 'row-1', 'insert', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('e1', ((2 << 56) | (1 << 40) | 42), 'estate', 'row-1', 'insert', 0, 0, 0, 0, 0, 'tester');

-- @variant SENTINEL_RUST
-- Rust refused_packed_estate and null_packed_source_refused_before_any_write, before the refused rows.
-- Role: R1 sentinel (1e9,0,1), written before the columns; both indexes hold literal names. The columns are
-- added NOT NULL DEFAULT 0 and the connection is then DQS off. Rust complete-tuple test inserts its three
-- intact rows (1790000000000,65535,127), (0,65535,127), (0,0,0) after this fixture is copied.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000008-0000-4000-9000-00000000e001', ((1 << 56) | 1000000000), '00000000-0000-0000-0000-000000000000', '00000008-0000-4000-8000-000000000001', 'capture', 0, 0, 0, 0, 0, 'tester');
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;

-- @variant STALE_ROW_RUST
-- Rust one_stale_index_reports_only_that_index. Roles: R1, R2 are packed-zero legacy rows (hlc 0), written
-- before the row index, which is stale (built before the columns). Columns are added NOT NULL DEFAULT 0, then
-- the chronological index is built and agrees with the table. R3 (1790000000000,7,1) is intact, written after
-- the columns.
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000009-0000-4000-9000-00000000e001', 0, '00000000-0000-0000-0000-000000000000', '00000009-0000-4000-8000-000000000001', 'capture', 0, 0, 0, 0, 0, 'tester');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000009-0000-4000-9000-00000000e002', 0, '00000000-0000-0000-0000-000000000000', '00000009-0000-4000-8000-000000000002', 'capture', 0, 0, 0, 0, 0, 'tester');
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
ALTER TABLE "_storagekit_audit" ADD COLUMN "physical_time" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "logical_count" INTEGER NOT NULL DEFAULT 0;
ALTER TABLE "_storagekit_audit" ADD COLUMN "node_id" INTEGER NOT NULL DEFAULT 0;
CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "physical_time", "logical_count", "node_id", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('00000009-0000-4000-9000-00000000e003', ((1 << 56) | (7 << 40) | (1790000000000 & 0xFFFFFFFFFF)), 1790000000000, 7, 1, '00000000-0000-0000-0000-000000000000', '00000009-0000-4000-8000-000000000003', 'capture', 0, 0, 0, 0, 0, 'tester');
