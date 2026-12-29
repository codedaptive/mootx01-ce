-- One query per line. Lines that are empty or start with "--" are skipped.
-- Each query returns one TEXT column; values are rendered with quote(), so
-- the storage class shows (NULL, 1, 1.5, 'text', X'00FF'). Newlines in the
-- stored CREATE text are replaced by a space, so every row is one line.
SELECT quote(id) || '|' || quote(wing) || '|' || quote(body) || '|' || quote(weight) || '|' || quote(payload) || '|' || quote(flags) FROM main.drawers ORDER BY id;
SELECT quote(id) || '|' || quote(subject) || '|' || quote(predicate) || '|' || quote(object) FROM main.kg_facts ORDER BY id;
SELECT quote(name) || '|' || quote(seq) FROM main.sqlite_sequence ORDER BY name;
SELECT quote(source_id) || '|' || quote(target_id) || '|' || quote(kind) FROM main.tunnels ORDER BY source_id, target_id, kind;
SELECT quote(id) || '|' || quote(drawer_id) || '|' || quote(note) FROM main.recall_trace ORDER BY id;
SELECT quote(id) || '|' || quote(wing) FROM main.heavy_drawers ORDER BY id;
SELECT quote(type) || '|' || quote(name) || '|' || quote(tbl_name) || '|' || replace(quote(sql), char(10), ' ') FROM main.sqlite_master WHERE name NOT LIKE 'sqlite_autoindex_%' ORDER BY type, name;
