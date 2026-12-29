// codechi:test rit

use locus_kit::schema;
use locus_kit_schema_migrations::{upgrade_path, SchemaUpgradePath};
use persistence_kit::generated_column::GeneratedColumn;
use persistence_kit::generated_column::GeneratedExpression;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::types::ColumnType;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;

use super::support::*;

#[test]
fn schema_21_estate_lands_at_22_with_template_bitmap_zero() {
    let db = TempDb::new();
    {
        let current = schema::schema();
        let kg_facts = current.tables.iter().find(|t| t.name == "kg_facts").unwrap();
        let columns = kg_facts.columns.iter().filter(|c| c.name != "template_bitmap").cloned().collect();
        let v21 = SchemaDeclaration {
            kit_id: "LocusKit".into(),
            version: 21,
            tables: vec![table("kg_facts", columns, &["id"]).with_generated_columns(vec![
                GeneratedColumn::new(
                    "g_state_cluster",
                    ColumnType::Int,
                    GeneratedExpression::BitAnd(
                        Box::new(GeneratedExpression::Column("adjectiveBitmap".to_string())),
                        Box::new(GeneratedExpression::Literal(0x3F)),
                    ),
                ),
            ])],
            indices: Vec::new(),
            migrations: Vec::new(),
        };
        let storage = open(&db.path);
        storage.open(&v21).expect("stamp at 21");
        assert!(!columns_exist(&storage, "kg_facts", &["template_bitmap"]));
        let mut row = BTreeMap::new();
        for column in &v21.tables[0].columns {
            let value = if column.nullable { TypedValue::Null } else if let Some(v) = &column.default_value { v.clone() } else {
                match column.column_type {
                    persistence_kit::types::ColumnType::Timestamp => TypedValue::Text("2024-01-01T00:00:00Z".into()),
                    persistence_kit::types::ColumnType::Bitmap => TypedValue::Bitmap(0),
                    persistence_kit::types::ColumnType::Int => TypedValue::Int(0),
                    _ => TypedValue::Text(String::new()),
                }
            };
            row.insert(column.name.clone(), value);
        }
        for (k, v) in [("id", "f-v21-1"), ("subject", "sky"), ("predicate", "is"), ("object", "blue")] {
            row.insert(k.to_string(), TypedValue::Text(v.into()));
        }
        storage.row_store().insert("kg_facts", row).expect("v21 fact");
        storage.close().unwrap();
    }
    assert_eq!(upgrade_path(21), SchemaUpgradePath::Upgrade { from: 21 });
    let storage = open(&db.path);
    crate::support::upgrade(storage.as_ref());
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    let rows = storage.row_store().query("kg_facts", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Text("f-v21-1".into())));
    assert!(matches!(rows[0].get("template_bitmap"), Some(TypedValue::Bitmap(0)) | Some(TypedValue::Int(0))));
}
