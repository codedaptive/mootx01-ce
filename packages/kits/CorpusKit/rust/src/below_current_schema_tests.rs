use crate::below_current_schema::{below_current_schema, BelowCurrentSchema};
use persistence_kit::SchemaDeclaration;
use std::collections::HashMap;

#[test]
fn below_current_schema_cases() {
    let declarations = [SchemaDeclaration::new("New", 7, vec![]), SchemaDeclaration::new("K", 5, vec![])];
    let below = |reason: &str, stored, required| Some(BelowCurrentSchema { reason: reason.into(), stored, required });
    let former = below("corpus schema New is recorded under its former id Old at version 2", 0, 7);
    for (name, versions, expected) in [
        ("current", HashMap::from([("K", 5)]), None),
        ("absent", HashMap::new(), None),
        ("above", HashMap::from([("K", 6)]), None),
        ("below", HashMap::from([("K", 3)]), below("corpus schema K is at version 3, current is 5", 3, 5)),
        ("former only", HashMap::from([("Old", 2)]), former.clone()),
        ("both ids", HashMap::from([("Old", 2), ("New", 7)]), None),
        ("former first", HashMap::from([("Old", 2), ("K", 3)]), former),
    ] {
        let found = below_current_schema(&declarations, &[("Old", "New")], &mut |id| {
            Ok(versions.get(id).copied().unwrap_or(0))
        }).unwrap();
        assert_eq!(found, expected, "{name}");
    }
}
