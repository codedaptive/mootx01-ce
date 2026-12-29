// codechi:test zit

use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use persistence_kit::error::StorageError;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::Storage;
use super::support::*;
use super::support_registration::*;
use super::support_assertions::*;

#[test]
fn sqlite_open_existing_then_a_later_hop_drops_the_table() {
    let dir = ScratchDir::new("oex_sqlite_drop");
    let path = dir.file("estate.sqlite");
    write_legacy_estate(&sqlite_at(&path));

    let reader = sqlite_at(&path);
    reader.open_existing(&legacy_at(3)).expect("the frozen declaration registers read-only");
    assert_later_hop_drops_the_registered_table(&reader, crate::admitted::sqlite);
}
