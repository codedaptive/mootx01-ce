// codechi:test zut
use super::*;

const EXACT: &str = "a1B2c3D4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
const UPPER: &str = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D";
const LOWER: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
const OTHER: &str = "11111111-2222-4333-8444-555555555555";

const GOOD_LINEAGE: &str = "99999999-8888-4777-8666-555555555555";
const BAD_LINEAGE: &str = "not-a-uuid";

fn store_with_copies(copies: &[(&str, &str, &str)]) -> InMemoryDrawerStore {
    let store = open_store();
    store.add_drawer(&sample_drawer("template", "w", "r", "template"), NOW).unwrap();
    let rows = store.storage().row_store();
    let template = rows.query(T_DRAWERS, None, &[], None, None).unwrap().remove(0).values;
    for (id, content, lineage) in copies {
        let mut values = template.clone();
        for (column, text) in [("id", id), ("content", content), ("lineageID", lineage)] {
            values.insert(column.into(), TypedValue::Text(text.to_string()));
        }
        rows.insert(T_DRAWERS, values).unwrap();
    }
    store
}

#[test]
fn preferred_drawers_decodes_only_each_ids_preferred_copy() {
    type Case<'a> = (&'a str, &'a [(&'a str, &'a str, &'a str)], &'a [&'a str], &'a [(&'a str, Result<&'a str, &'a str>)]);
    let cases: [Case; 6] = [
        (
            "exact over upper and lower",
            &[(LOWER, "lower", GOOD_LINEAGE), (UPPER, "upper", GOOD_LINEAGE), (EXACT, "exact", GOOD_LINEAGE)],
            &[EXACT],
            &[(EXACT, Ok("exact"))],
        ),
        (
            "upper over lower",
            &[(LOWER, "lower", GOOD_LINEAGE), (UPPER, "upper", GOOD_LINEAGE)],
            &[EXACT],
            &[(EXACT, Ok("upper"))],
        ),
        ("missing id", &[(OTHER, "other", GOOD_LINEAGE)], &[EXACT, OTHER], &[(OTHER, Ok("other"))]),
        (
            "corrupt copy that is not preferred",
            &[(LOWER, "lower", BAD_LINEAGE), (UPPER, "upper", GOOD_LINEAGE)],
            &[UPPER],
            &[(UPPER, Ok("upper"))],
        ),
        (
            "corrupt preferred copy",
            &[(LOWER, "lower", GOOD_LINEAGE), (UPPER, "upper", BAD_LINEAGE), (OTHER, "other", GOOD_LINEAGE)],
            &[UPPER, OTHER],
            &[(UPPER, Err("lineageID")), (OTHER, Ok("other"))],
        ),
        ("no ids", &[(OTHER, "other", GOOD_LINEAGE)], &[], &[]),
    ];
    for (name, copies, ids, expected) in cases {
        let store = store_with_copies(copies);
        let found = preferred_drawers(store.storage().row_store().as_ref(), ids).unwrap();
        assert_eq!(found.len(), expected.len(), "{name}");
        for (id, outcome) in expected {
            match (&found[id], outcome) {
                (Ok(drawer), Ok(content)) => assert_eq!(drawer.content, *content, "{name}"),
                (Err(LocusKitError::CorruptStoredValue { column, .. }), Err(expected)) => assert_eq!(column, expected, "{name}"),
                (actual, _) => panic!("{name}: {id} gave {actual:?}"),
            }
        }
    }
}
