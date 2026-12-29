// codechi:test zut
use std::fs;

use genius_locus_kit::estate_catalog::EstateRecord;

use super::install_key_conflict;

macro_rules! rows {
    ($runner:ident; $($name:ident: $value:expr),+ $(,)?) => {
        $(#[test] fn $name() { $runner($value); })+
    };
}

// (flat key byte, destination key bytes, database at the destination, conflict)
// A destination of None is a directory at db.key: occupied, but unreadable.
rows!(destination_key_decides_relocation;
    different_key: (Some(0x41), Some(&[0x42; 32][..]), false, true),
    equal_key: (Some(0x41), Some(&[0x41; 32][..]), false, false),
    plaintext_with_destination_database: (None, Some(&[0x42; 32][..]), true, true),
    plaintext_without_destination_database: (None, Some(&[0x42; 32][..]), false, false),
    unreadable_destination_key: (None, None, false, true),
    malformed_destination_key: (None, Some(&[0x42; 3][..]), false, true),
);

fn destination_key_decides_relocation(
    (flat, held, database, expected): (Option<u8>, Option<&[u8]>, bool, bool),
) {
    let dir = std::env::temp_dir().join(format!("glk-key-conflict-{}", uuid::Uuid::new_v4()));
    let record = EstateRecord::new("default", dir.join("databases/default"));
    fs::create_dir_all(&record.directory).unwrap();
    if let Some(byte) = flat {
        fs::write(dir.join("db.key"), [byte; 32]).unwrap();
    }
    let destination = record.directory.join("db.key");
    match held {
        Some(bytes) => fs::write(destination, bytes).unwrap(),
        None => fs::create_dir(destination).unwrap(),
    }
    if database {
        fs::write(record.database_path(), b"estate.sqlite").unwrap();
    }
    let conflict = install_key_conflict(&dir, &record);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(conflict, Ok(expected));
}
