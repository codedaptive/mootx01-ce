-- Shared plaintext reserve-12 historical audit fixture (S-152, S-276).
-- Recipe only: the isolated ignored Rust generator builds the database from this file.
-- Its generation command, run from the repository root, is in historical_reserve12.provenance.txt.
--
-- Before this SQL: routed sqlite_open_v2 on a new scratch file (DQS off), then
-- sqlite3_file_control(SQLITE_FCNTL_RESERVE_BYTES, 12), checked for SQLITE_OK,
-- BEFORE the first page write. No PRAGMA sets the reserve and no header is patched.
-- Next enable DQS DML and DDL on that test-only connection so the real S-72
-- chronological index definitions below can resolve the absent names as literals.
-- No key is applied. Close, reopen read-only through the routed DQS-off opener,
-- verify integrity and geometry, and only then publish the bytes.
--
-- OLD_SHAPE's 17 columns, nullable reason, no physical_time/logical_count/node_id,
-- both packed indexes and both genuine pre-column chronological indexes.
-- No migration ledger. Every UUID is uppercase TEXT. The two packed integers
-- recover (1000000000000, 3, 7) and (42, 1, 2), respectively.
-- This recipe promises no byte-for-byte regeneration across engines or runs.

PRAGMA page_size = 4096;
PRAGMA journal_mode = DELETE;
BEGIN;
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
  VALUES ('0000000A-0000-4000-9000-00000000E001', 504407456800378880, '0000000A-0000-4000-A000-000000000001', '0000000A-0000-4000-8000-000000000001', 'insert', 0, 0, 0, 0, 0, 'reserve12-fixture');
INSERT INTO "_storagekit_audit" ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
  VALUES ('0000000A-0000-4000-9000-00000000E002', 144116287587483690, '0000000A-0000-4000-A000-000000000001', '0000000A-0000-4000-8000-000000000002', 'insert', 0, 0, 0, 0, 0, 'reserve12-fixture');
COMMIT;
