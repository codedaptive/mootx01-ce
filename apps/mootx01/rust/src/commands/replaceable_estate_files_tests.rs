// codechi:test rit
use std::path::PathBuf;

use genius_locus_kit::EstateRecord;

use super::replaceable_estate_files;

#[test]
fn registered_estate_files_replaceable_estate_files_in_order() {
    let record = EstateRecord::new("work", "/estates/work");
    let expected: Vec<PathBuf> = [
        "estate.json",
        "estate.pid",
        "estate.sqlite",
        "estate.sqlite-wal",
        "estate.sqlite-shm",
        "estate.queue.sqlite",
        "estate.queue.sqlite-wal",
        "estate.queue.sqlite-shm",
        "estate.vectors.vec",
        "encode.drain.lease",
        "no-encrypt",
        "db.key",
        "estate.sqlite.pre-encryption",
        "estate.sqlite.pre-encryption-wal",
        "estate.sqlite.pre-encryption-shm",
    ]
    .iter()
    .map(|name| PathBuf::from("/estates/work").join(name))
    .collect();
    assert_eq!(replaceable_estate_files(&record), expected);
}
