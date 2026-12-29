BEGIN;
CREATE TABLE kg_facts_v10 (
 id TEXT NOT NULL PRIMARY KEY,
 subject TEXT NOT NULL,
 predicate TEXT NOT NULL,
 object TEXT NOT NULL,
 sourceDrawerID TEXT NOT NULL,
 adjectiveBitmap INTEGER NOT NULL,
 operationalBitmap INTEGER NOT NULL,
 provenanceBitmap INTEGER NOT NULL,
 filedAt TEXT NOT NULL,
 ext TEXT,
 g_state_cluster INTEGER GENERATED ALWAYS AS (adjectiveBitmap & 63) VIRTUAL
);
INSERT INTO kg_facts_v10 (id, subject, predicate, object, sourceDrawerID, adjectiveBitmap, operationalBitmap, provenanceBitmap, filedAt, ext)
 SELECT id, subject, predicate, object,
        CASE WHEN foreignSourceKey <> '' THEN foreignSourceKey ELSE sourceDrawerID END,
        adjectiveBitmap, operationalBitmap, provenanceBitmap, filedAt, ext FROM kg_facts;
DROP TABLE kg_facts;
ALTER TABLE kg_facts_v10 RENAME TO kg_facts;
DROP TABLE IF EXISTS fact_extractor_models;
UPDATE _storagekit_migrations SET version = 10 WHERE kit_id = 'LocusKit';
COMMIT;
