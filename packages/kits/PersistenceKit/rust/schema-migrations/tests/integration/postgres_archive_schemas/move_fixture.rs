use super::support::run;
use persistence_kit::sql_quoting::quote_identifier;

pub(super) fn create_old_forms(c: &mut postgres::Client, a: &str, b: &str) {
    let (a_s, b_s) = (quote_identifier(a), quote_identifier(b));

    run(
        c,
        &format!(
            r#"CREATE SCHEMA {a_s};
               CREATE TABLE {a_s}."_storagekit_meta" ("key" TEXT PRIMARY KEY, "value" TEXT NOT NULL);
               INSERT INTO {a_s}."_storagekit_meta" VALUES ('schema_version:persistence-kit', '1');
               CREATE TABLE {a_s}."items" ("label" TEXT PRIMARY KEY, "n" BIGINT NOT NULL);
               CREATE INDEX "items_n_idx" ON {a_s}."items" ("n");
               INSERT INTO {a_s}."items" VALUES ('alpha', 1), ('beta', 2);"#
        ),
    );
    run(
        c,
        &format!(
            r#"CREATE SCHEMA {b_s};
               CREATE TABLE {b_s}."_storagekit_meta" ("key" TEXT PRIMARY KEY, "value" TEXT NOT NULL);
               INSERT INTO {b_s}."_storagekit_meta" VALUES ('schema_version:persistence-kit', '1');
               CREATE TABLE {b_s}."items" ("label" TEXT PRIMARY KEY, "n" BIGINT NOT NULL);
               CREATE INDEX "items_n_idx" ON {b_s}."items" ("n");
               INSERT INTO {b_s}."items" VALUES ('gamma', 3), ('delta', 4);
               CREATE TABLE {b_s}."ds_items" ("__ds_pk" BIGINT GENERATED ALWAYS AS IDENTITY,
                 "label" TEXT COLLATE "C" NOT NULL, PRIMARY KEY ("__ds_pk"));
               INSERT INTO {b_s}."ds_items" ("label") VALUES ('first');
               CREATE TABLE {b_s}."parted" ("k" BIGINT NOT NULL, "v" TEXT, PRIMARY KEY ("k"))
                 PARTITION BY RANGE ("k");
               CREATE TABLE {b_s}."parted_p0" PARTITION OF {b_s}."parted" FOR VALUES FROM (0) TO (100);
               INSERT INTO {b_s}."parted" VALUES (5, 'five');"#
        ),
    );
    run(
        c,
        "CREATE SCHEMA \"pk_foo\"; CREATE TABLE \"pk_foo\".\"keep\" (\"label\" TEXT PRIMARY KEY); \
         INSERT INTO \"pk_foo\".\"keep\" VALUES ('kept'); \
         CREATE SCHEMA \"moot\"; CREATE TABLE moot._storagekit_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); CREATE TABLE \"moot\".\"estate_rows\" (\"label\" TEXT PRIMARY KEY); \
         INSERT INTO \"moot\".\"estate_rows\" VALUES ('estate');",
    );

}
