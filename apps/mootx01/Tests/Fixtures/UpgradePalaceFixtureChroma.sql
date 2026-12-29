CREATE TABLE collections (id TEXT PRIMARY KEY, name TEXT NOT NULL, dimension INTEGER, database_id TEXT NOT NULL, config_json_str TEXT, schema_str TEXT);
CREATE TABLE segments (id TEXT PRIMARY KEY, type TEXT NOT NULL, scope TEXT NOT NULL, collection TEXT NOT NULL);
CREATE TABLE embeddings (id INTEGER PRIMARY KEY, segment_id TEXT NOT NULL, embedding_id TEXT NOT NULL, seq_id BLOB NOT NULL, created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP, UNIQUE (segment_id, embedding_id));
CREATE TABLE embedding_metadata (id INTEGER REFERENCES embeddings(id), key TEXT NOT NULL, string_value TEXT, int_value INTEGER, float_value REAL, bool_value INTEGER, PRIMARY KEY (id, key));
INSERT INTO collections (id, name, dimension, database_id) VALUES ('c-drawers', 'mempalace_drawers', 384, 'db-default');
INSERT INTO segments (id, type, scope, collection) VALUES ('seg-meta-drawers', 'urn:chroma:segment/metadata/sqlite', 'METADATA', 'c-drawers');
INSERT INTO embeddings (id, segment_id, embedding_id, seq_id) VALUES (1, 'seg-meta-drawers', 'drawer_alpha_0001', x'01');
INSERT INTO embedding_metadata (id, key, string_value) VALUES
 (1, 'chroma:document', 'Alpha decision content with detail.'),
 (1, 'wing', 'mootx01'),
 (1, 'hall', 'hall_general'),
 (1, 'room', 'decisions'),
 (1, 'filed_at', '2026-05-04T19:58:47.837740'),
 (1, 'source_file', 'notes/alpha.md'),
 (1, 'added_by', 'skippy');
