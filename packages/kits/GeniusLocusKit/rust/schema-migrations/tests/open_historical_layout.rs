use genius_locus_kit::estate_format::EstateFormatStore;
use persistence_kit::{SchemaDeclaration, Storage};

pub(super) fn open_historical_layout(storage: &dyn Storage, frozen: &SchemaDeclaration) {
    let format = EstateFormatStore::schema_declaration();
    let mut remaining = frozen.clone();
    remaining.tables.retain(|table| {
        !format.tables.iter().any(|owned| owned.name == table.name)
            && !storage.table_exists(&table.name).unwrap()
    });
    remaining.indices.retain(|index| remaining.tables.iter().any(|table| table.name == index.table));
    storage.open(&remaining).unwrap();
}
