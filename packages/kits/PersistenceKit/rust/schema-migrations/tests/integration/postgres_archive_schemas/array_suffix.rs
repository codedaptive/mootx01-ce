use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::sql_quoting::{quote_identifier, quote_string_literal};
use super::support::*;
use super::support_catalog::*;

#[test]
fn a_taken_array_type_name_is_suffixed() {
    let Some(db) = TestDatabase::from_env("a_taken_array_type_name_is_suffixed") else {
        return;
    };
    let mut c = raw(&db);
    create_items(&mut c, OLD_FORM_SIMPLE, &["alpha", "beta"]);
    let base = archived_name(&mut c, OLD_FORM_SIMPLE, "items");
    let array_type = format!("_{base}");
    run(
        &mut c,
        &format!(
            "CREATE SCHEMA {arch}; CREATE DOMAIN {arch}.{t} AS TEXT",
            arch = quote_identifier(ARCHIVE_SCHEMA_NAME),
            t = quote_identifier(&array_type),
        ),
    );

    let got = archive(&db);

    let items = got.iter().find(|r| r.source_name == "items").expect("the items table is archived");
    assert_eq!(items.archived_name, format!("{base}_2"), "the name whose array type is held gets the _2 suffix");
    assert_eq!(
        rows(
            &mut c,
            &format!(
                "SELECT t.typtype::text || '|' || t.typname::text FROM pg_type t \
                 JOIN pg_namespace n ON n.oid = t.typnamespace \
                 WHERE n.nspname = {} AND t.typname = {}",
                quote_string_literal(ARCHIVE_SCHEMA_NAME),
                quote_string_literal(&array_type),
            ),
        ),
        [format!("d|{array_type}")],
        "the domain is untouched: still a domain of that name in moot_archive",
    );
    assert_eq!(
        rows(
            &mut c,
            &format!("SELECT \"label\" FROM {} ORDER BY \"label\"", in_archive(&format!("{base}_2"))),
        ),
        ["alpha", "beta"],
        "the moved table reads back its rows under the suffixed name",
    );
    let manifest = manifest_rows(&mut c);
    assert!(
        manifest.contains(&format!("{OLD_FORM_SIMPLE}|items|{base}_2|r")),
        "the manifest records the suffixed name: {manifest:?}",
    );
}
