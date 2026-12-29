//! Put back the table declarations a rolled-back transaction registered.

use super::*;

/// Restore this write's snapshot without overwriting later registrations.
/// Registration identities and owners are compared with the written snapshot,
/// not layouts: a later registration of the same layout must survive too.
/// Starting from the earlier snapshot retains its exact table/index order and
/// primary metadata; later registrations are then carried forward unchanged.
pub(super) fn restore_table_declarations(
    inner: &mut Inner,
    previous: Option<SchemaDeclaration>,
    previous_owners: BTreeMap<String, String>,
    previous_identities: BTreeMap<String, Arc<TableRegistrationIdentity>>,
    written: SchemaDeclaration,
    written_owners: BTreeMap<String, String>,
    written_identities: BTreeMap<String, Arc<TableRegistrationIdentity>>,
) {
    let current = inner.schema.take().expect("registration sets a schema");
    let later_tables: Vec<_> = current.tables.iter().filter(|table| {
        let same_identity = inner.table_registration_ids.get(&table.name)
            .zip(written_identities.get(&table.name))
            .is_some_and(|(current, written)| Arc::ptr_eq(current, written));
        !same_identity || inner.table_kit_ids.get(&table.name) != written_owners.get(&table.name)
    }).map(|table| (
        table.clone(),
        inner.table_kit_ids.get(&table.name).cloned(),
        inner.table_registration_ids[&table.name].clone(),
    )).collect();
    // A later read-only registration can also prune its own dropped entries.
    // Their absence must survive, just as a later replacement must survive.
    let later_removals: Vec<_> = written.tables.iter()
        .filter(|table| !current.tables.iter().any(|now| now.name == table.name))
        .map(|table| table.name.clone()).collect();
    // Indices go by name: registration adds only names the schema lacks, so a
    // name absent from the written view is a later addition. `open_existing`
    // declarations, never undone, are carried first, so each survives, even
    // under a name this write also declared, with the definition it gave.
    // Every carried name the restored schema lacks is declared again.
    let carried_indices: Vec<_> = inner.open_existing_indices.values().cloned()
        .chain(current.indices.iter()
            .filter(|index| !written.indices.iter().any(|saved| saved.name == index.name))
            .cloned())
        .collect();

    inner.schema = previous;
    inner.table_kit_ids = previous_owners;
    inner.table_registration_ids = previous_identities;
    if !later_tables.is_empty() || !carried_indices.is_empty() {
        let restored = inner.schema.get_or_insert_with(|| SchemaDeclaration {
            tables: Vec::new(),
            indices: Vec::new(),
            ..current
        });
        for (table, owner, identity) in later_tables {
            inner.table_registration_ids.insert(table.name.clone(), identity);
            match owner {
                Some(owner) => { inner.table_kit_ids.insert(table.name.clone(), owner); }
                None => { inner.table_kit_ids.remove(&table.name); }
            }
            if let Some(prior) = restored.tables.iter_mut().find(|prior| prior.name == table.name) {
                *prior = table;
            } else {
                restored.tables.push(table);
            }
        }
        for index in carried_indices {
            if !restored.indices.iter().any(|prior| prior.name == index.name) {
                restored.indices.push(index);
            }
        }
    }
    if let Some(restored) = &mut inner.schema {
        restored.tables.retain(|table| !later_removals.contains(&table.name));
    }
    for name in later_removals {
        inner.table_kit_ids.remove(&name);
        inner.table_registration_ids.remove(&name);
    }
}
