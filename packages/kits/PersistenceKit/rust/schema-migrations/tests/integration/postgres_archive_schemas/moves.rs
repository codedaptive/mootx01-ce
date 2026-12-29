use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::sql_quoting::quote_string_literal;
use persistence_kit_schema_migrations::ArchivedRelation;
use super::support::*;
use super::support_catalog::*;

#[test]
fn moves_both_old_forms_with_indexes_identity_and_partitions() {
    let Some(db) = TestDatabase::from_env("moves_both_old_forms_with_indexes_identity_and_partitions") else {
        return;
    };
    let mut c = raw(&db);
    let (a, b) = (OLD_FORM_SIMPLE, OLD_FORM_HYPHENATED);
    super::move_fixture::create_old_forms(&mut c, a, b);
    let before_a = relations_in(&mut c, a);
    let before_b = relations_in(&mut c, b);
    let kinds_b: std::collections::BTreeSet<&str> = before_b.iter().map(|(_, k)| k.as_str()).collect();
    for kind in ["r", "p", "i", "I", "S"] {
        assert!(kinds_b.contains(kind), "schema B holds a relation of kind {kind}: {before_b:?}");
    }

    let mut expected: Vec<ArchivedRelation> = Vec::new();
    let mut manifest_expected: Vec<String> = Vec::new();
    for (schema, relations) in [(a, &before_a), (b, &before_b)] {
        for (name, kind) in relations {
            let archived = archived_name(&mut c, schema, name);
            manifest_expected.push(format!("{schema}|{name}|{archived}|{kind}"));
            expected.push(ArchivedRelation {
                source_schema: schema.to_string(),
                source_name: name.clone(),
                archived_name: archived,
            });
        }
    }
    expected.sort_by(|x, y| (&x.source_schema, &x.source_name).cmp(&(&y.source_schema, &y.source_name)));
    manifest_expected.sort();

    let got = archive(&db);

    assert_eq!(got, expected, "one entry per relation moved, sorted by (source schema, source name)");

    for schema in [a, b] {
        assert!(relations_in(&mut c, schema).is_empty(), "{schema} holds no relations after the move");
        assert!(schema_exists(&mut c, schema), "{schema} still exists");
    }
    assert_eq!(rows(&mut c, "SELECT \"label\" FROM \"pk_foo\".\"keep\""), ["kept"]);
    assert_eq!(rows(&mut c, "SELECT \"label\" FROM \"moot\".\"estate_rows\""), ["estate"]);

    let mut archive_names: Vec<String> = relations_in(&mut c, ARCHIVE_SCHEMA_NAME)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !name.starts_with(ARCHIVE_MANIFEST_TABLE_NAME))
        .collect();
    let mut moved_names: Vec<String> = got.iter().map(|r| r.archived_name.clone()).collect();
    archive_names.sort();
    moved_names.sort();
    assert_eq!(archive_names, moved_names, "nothing but the moved relations lands in moot_archive");

    let mut manifest = manifest_rows(&mut c);
    manifest.sort();
    assert_eq!(manifest, manifest_expected, "manifest rows match the return value");
    let columns: Vec<String> = rows(
        &mut c,
        &format!(
            "SELECT column_name::text || ' ' || data_type::text || ' ' || \
             CASE WHEN is_nullable = 'YES' THEN 'YES' ELSE 'NO' END \
             FROM information_schema.columns \
             WHERE table_schema = {} AND table_name = {} ORDER BY column_name",
            quote_string_literal(ARCHIVE_SCHEMA_NAME),
            quote_string_literal(ARCHIVE_MANIFEST_TABLE_NAME),
        ),
    );
    assert_eq!(columns, MANIFEST_COLUMNS, "the manifest has the declared columns");
    let key: Vec<String> = rows(
        &mut c,
        &format!(
            "SELECT pg_get_constraintdef(k.oid) FROM pg_constraint k \
             JOIN pg_class r ON r.oid = k.conrelid JOIN pg_namespace n ON n.oid = r.relnamespace \
             WHERE n.nspname = {} AND r.relname = {} AND k.contype = 'p'",
            quote_string_literal(ARCHIVE_SCHEMA_NAME),
            quote_string_literal(ARCHIVE_MANIFEST_TABLE_NAME),
        ),
    );
    assert_eq!(key, ["PRIMARY KEY (archived_name)"], "the manifest is keyed by archived name");

    let archived = |schema: &str, name: &str| -> String {
        got.iter()
            .find(|r| r.source_schema == schema && r.source_name == name)
            .unwrap_or_else(|| panic!("{schema}.{name} was not archived"))
            .archived_name
            .clone()
    };
    assert_eq!(
        rows(&mut c, &format!("SELECT \"label\", \"n\"::text FROM {} ORDER BY \"label\"", in_archive(&archived(a, "items")))),
        ["alpha|1", "beta|2"],
    );
    assert_eq!(
        rows(&mut c, &format!("SELECT \"key\", \"value\" FROM {}", in_archive(&archived(a, "_storagekit_meta")))),
        ["schema_version:persistence-kit|1"],
    );
    assert_eq!(
        rows(&mut c, &format!("SELECT \"label\", \"n\"::text FROM {} ORDER BY \"label\"", in_archive(&archived(b, "items")))),
        ["delta|4", "gamma|3"],
    );
    assert_eq!(
        rows(&mut c, &format!("SELECT \"key\", \"value\" FROM {}", in_archive(&archived(b, "_storagekit_meta")))),
        ["schema_version:persistence-kit|1"],
    );

    let items_b = archived(b, "items");
    assert_eq!(
        rows(
            &mut c,
            &format!(
                "SELECT count(*)::text FROM pg_index i JOIN pg_class t ON t.oid = i.indrelid \
                 JOIN pg_namespace n ON n.oid = t.relnamespace \
                 WHERE n.nspname = {} AND t.relname = {}",
                quote_string_literal(ARCHIVE_SCHEMA_NAME),
                quote_string_literal(&items_b),
            ),
        ),
        ["2"],
        "the primary key and the secondary index both moved with the table",
    );

    let ds_items = archived(b, "ds_items");
    let next: i64 = c
        .query_one(
            &format!("INSERT INTO {} (\"label\") VALUES ('second') RETURNING \"__ds_pk\"", in_archive(&ds_items)),
            &[],
        )
        .expect("insert into the identity table after the move")
        .get(0);
    assert_eq!(next, 2, "the identity sequence continues after the moved row");

    let parted = archived(b, "parted");
    let part = archived(b, "parted_p0");
    run(&mut c, &format!("INSERT INTO {} (\"k\", \"v\") VALUES (6, 'six')", in_archive(&parted)));
    assert_eq!(
        rows(&mut c, &format!("SELECT \"k\"::text, \"v\" FROM {} ORDER BY \"k\"", in_archive(&parted))),
        ["5|five", "6|six"],
        "the moved parent reads its partition's rows",
    );
    assert_eq!(
        rows(&mut c, &format!("SELECT count(*)::text FROM {}", in_archive(&part))),
        ["2"],
        "the routed row landed in the moved partition",
    );
}

