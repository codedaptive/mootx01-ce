// codechi:test rit
//! V16 and V17: shard create and merge with a zero-length file beside its aside.

use crate::common;
use common::ScratchDir;
use persistence_kit::{EstateEncryptionConfig, SqliteShard, Storage};

use super::support::*;
use super::support_asserts::*;

/// V16. R-123. `SqliteShard::create` on a path that is already a zero-length file,
/// with the shard's aside beside it. The guard runs before the O_EXCL claim, so the
/// refusal carries the guard text. Without the guard the claim would fail on the
/// existing name with a different error. The empty shard file and the aside are left
/// as they were.
#[test]
fn v16_shard_create_empty_orphan_refuses() {
    let scratch = ScratchDir::new("pk_orphan_v16");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let shard = plant_empty_canonical(&dir, SHARD_NAME);
    let aside = plant_aside(&dir, SHARD_ASIDE_NAME);
    assert_state(&shard, estate_encryption::EstateFileState::Empty);
    let expected = guard_text(&shard);
    let configuration = config(&dir.join(ESTATE_NAME), &backup, EstateEncryptionConfig::plaintext());

    let err = match SqliteShard::create(&shard.to_string_lossy(), &configuration) {
        Ok(_) => panic!("SqliteShard::create must refuse a zero-length shard path with an aside, but it returned a shard for {shard:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteShard::create (zero-length)");
    assert_empty_and_aside_untouched(&shard, &aside);
    assert_listing(&dir, &[SHARD_NAME, SHARD_ASIDE_NAME]);
}

/// V17. R-123. `merge_shard` whose shard source is a zero-length regular file with its
/// aside beside it. The guard runs on `shard_path` before the ATTACH, so the refusal
/// carries the guard text and names the shard's aside, and the shard file and the
/// aside are left as they were, with no sidecar created. The merge target is covered
/// by V12 and V13: an estate file that is zero bytes beside an aside is refused at
/// open, so no merge can run against it.
#[test]
fn v17_merge_shard_empty_orphan_refuses() {
    let scratch = ScratchDir::new("pk_orphan_v17");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let storage = open_plaintext_estate(&dir, &backup);
    let shard = plant_empty_canonical(&dir, SHARD_NAME);
    let aside = plant_aside(&dir, SHARD_ASIDE_NAME);
    assert_state(&shard, estate_encryption::EstateFileState::Empty);
    let expected = guard_text(&shard);

    let err = match storage.merge_shard(&shard.to_string_lossy(), &[COPY_ITEMS.to_string()]) {
        Ok(()) => panic!("merge_shard must refuse a zero-length shard path with an aside, but it attached {shard:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "Storage::merge_shard (zero-length shard)");
    assert_empty_and_aside_untouched(&shard, &aside);
    let shard_entries: Vec<String> =
        listing(&dir).into_iter().filter(|name| name.starts_with(SHARD_NAME)).collect();
    assert_eq!(
        shard_entries,
        vec![SHARD_NAME.to_string(), SHARD_ASIDE_NAME.to_string()],
        "the refused merge must leave no shard sidecar"
    );
}
