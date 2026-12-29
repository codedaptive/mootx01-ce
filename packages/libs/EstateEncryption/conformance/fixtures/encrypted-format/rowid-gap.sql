-- The R-76 rowid-gap tables. cross-port.sh runs source.sql and then this file, as
-- one batch, to build its second default source. This file is not an estate on
-- its own: the four gated tables (drawers, kg_facts, tunnels, recall_trace) come
-- from source.sql, and nothing here adds a row to them.
-- It is deterministic: no time function, no random function.
--
-- Why it exists (ESTATEENCRYPTION_SPEC § 10.1, R-76). The export copies each
-- table with INSERT INTO target.x SELECT * FROM main.x, and SELECT * does not
-- carry the rowid. SQLite's copy path for that statement (xferOptimization in
-- the vendored sqlite3.c) draws fresh rowids for a destination table that has
-- neither an INTEGER PRIMARY KEY nor an index. So sqlcipher_export alone gives a
-- rowid table of that shape rowids 1, 2, 3, ... in scan order and closes a gap
-- in its source rowids. Both ports' exports then run the ROWID PASS, which
-- writes such tables back with the source rowids. source.sql has no such gap,
-- so it cannot show this.
--
-- Each table below is made the same way: four rows are inserted, then rowid 2
-- is deleted, so the surviving rowids are 1, 3 and 4.
--
--   r              no INTEGER PRIMARY KEY, no index. Kept by the ROWID PASS.
--   "ds_""x y"     as r, with a name that needs quoting in SQL and in the
--                  digest's display escape. Kept by the ROWID PASS.
--   ipk            control: INTEGER PRIMARY KEY, so id is a column that
--                  SELECT * carries. Its rowids survive the export.
--   ix             control: an index on the destination's copy keeps the
--                  copied rowids (the other branch of xferOptimization).
--
-- The gate's content check requires each port's output digest to equal this
-- source's, so an export that renumbers r or "ds_""x y" fails it. The digest
-- must not be weakened to pass.

CREATE TABLE r(v);
INSERT INTO r(v) VALUES ('a'), ('b'), ('c'), ('d');
DELETE FROM r WHERE rowid = 2;

CREATE TABLE "ds_""x y"(v);
INSERT INTO "ds_""x y"(v) VALUES ('a'), ('b'), ('c'), ('d');
DELETE FROM "ds_""x y" WHERE rowid = 2;

CREATE TABLE ipk(id INTEGER PRIMARY KEY, v);
INSERT INTO ipk(id, v) VALUES (1, 'a'), (2, 'b'), (3, 'c'), (4, 'd');
DELETE FROM ipk WHERE id = 2;

CREATE TABLE ix(v);
CREATE INDEX ix_v ON ix(v);
INSERT INTO ix(v) VALUES ('a'), ('b'), ('c'), ('d');
DELETE FROM ix WHERE rowid = 2;
