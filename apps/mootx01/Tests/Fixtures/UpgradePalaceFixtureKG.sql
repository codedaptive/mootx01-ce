CREATE TABLE entities (id TEXT PRIMARY KEY, name TEXT NOT NULL, type TEXT DEFAULT 'unknown', properties TEXT DEFAULT '{}', created_at TEXT DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE triples (id TEXT PRIMARY KEY, subject TEXT NOT NULL, predicate TEXT NOT NULL, object TEXT NOT NULL, valid_from TEXT, valid_to TEXT, confidence REAL DEFAULT 1.0, source_closet TEXT, source_file TEXT, source_drawer_id TEXT, adapter_name TEXT, extracted_at TEXT DEFAULT CURRENT_TIMESTAMP);
INSERT INTO triples (id, subject, predicate, object, valid_from, valid_to, confidence, source_closet, source_file, source_drawer_id, adapter_name, extracted_at) VALUES
 ('t_fleet_works_with_skippy_0001', 'fleet', 'works_with', 'skippy', '2026-04-27', NULL, 1.0, 'closet_clarity_0004', 'notes/alpha.md', 'drawer_alpha_0001', 'general', '2026-04-28 02:48:07'),
 ('t_minimal_0002', 'skippy', 'knows', 'fleet', NULL, NULL, 0.75, NULL, NULL, NULL, NULL, NULL);
