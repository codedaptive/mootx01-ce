-- The plaintext estate every encrypted-format fixture is converted from.
-- Both ports build it by running this file as one batch, then encrypt it.
-- It is deterministic: no time function, no random function, no REAL whose
-- shortest text differs between SQLite releases (no -0.0, no long fractions).
-- The four tables the migrator counts (drawers, kg_facts, tunnels,
-- recall_trace) are present, with an AUTOINCREMENT table, a WITHOUT ROWID
-- table, an index, a view and a trigger, and every storage class.
CREATE TABLE drawers (
    id INTEGER PRIMARY KEY,
    wing TEXT NOT NULL,
    body TEXT,
    weight REAL,
    payload BLOB,
    flags INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX drawers_by_wing ON drawers (wing, id);
CREATE TABLE kg_facts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject TEXT NOT NULL,
    predicate TEXT NOT NULL,
    object TEXT
);
CREATE TABLE tunnels (
    source_id INTEGER NOT NULL,
    target_id INTEGER NOT NULL,
    kind TEXT NOT NULL,
    PRIMARY KEY (source_id, target_id, kind)
) WITHOUT ROWID;
CREATE TABLE recall_trace (
    id INTEGER PRIMARY KEY,
    drawer_id INTEGER NOT NULL,
    note TEXT NOT NULL
);
CREATE TRIGGER drawers_trace AFTER INSERT ON drawers
BEGIN
    INSERT INTO recall_trace (drawer_id, note) VALUES (NEW.id, 'filed ' || NEW.wing);
END;
CREATE VIEW heavy_drawers AS SELECT id, wing FROM drawers WHERE weight > 1.0;

INSERT INTO drawers (id, wing, body, weight, payload, flags) VALUES
    (1, 'alpha', 'plain text', 1.5, x'00ff10', 0),
    (2, 'alpha', 'caf' || char(233) || ' ' || char(26085, 26412), -2.25, NULL, 5),
    (3, 'beta', NULL, 1024.0, x'', 9223372036854775807),
    (4, 'beta', 'it''s quoted', NULL, x'deadbeef', -9223372036854775808),
    (7, 'gamma', '', 0.5, x'01', 1);
INSERT INTO kg_facts (subject, predicate, object) VALUES
    ('alpha', 'holds', 'drawer 1'),
    ('alpha', 'holds', 'drawer 2'),
    ('beta', 'links', NULL);
DELETE FROM kg_facts WHERE id = 2;
INSERT INTO kg_facts (subject, predicate, object) VALUES
    ('gamma', 'holds', 'drawer 7');
INSERT INTO tunnels (source_id, target_id, kind) VALUES
    (2, 1, 'see-also'),
    (1, 2, 'see-also'),
    (1, 7, 'derived'),
    (4, 3, 'contradicts');
